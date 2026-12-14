//! A local group makes decisions from one snapshot. Later actors cannot
//! read movements that happened halfway through the same simulation frame.
use super::*;
use hunt::Phase;
use soundscape::play;

#[derive(Clone, Copy)]
pub(super) struct Member {
    pub id: Entity,
    pub pos: Vec3,
    pub kind: Kind,
    pub sees: bool,
    pub phase: Phase,
    pub ready: bool,
    pub relocating: bool,
}
impl Member {
    fn attacking(self) -> bool {
        matches!(self.phase, Phase::Windup | Phase::Release)
    }
    fn close_to(self, other: Self) -> bool {
        self.pos.distance_squared(other.pos) < 26. * 26. && (self.pos.y - other.pos.y).abs() < 8.
    }
}
#[derive(Default)]
pub(crate) struct Comms {
    clock: f32,
    starts: Vec<(Member, f32)>,
    last_call: f32,
    contact: f32,
    engaged: bool,
    leader: bool,
}
impl Comms {
    pub(super) fn begin(
        &mut self,
        g: &Game,
        members: &[Member],
        c: &mut Commands,
        a: &AssetServer,
    ) {
        if self.clock > g.clock || self.clock == 0. || members.is_empty() {
            *self = Self {
                last_call: -8.,
                ..default()
            };
        }
        self.clock = g.clock;
        self.starts.retain(|(_, t)| g.clock - t < 0.5);
        let Some(leader) = members
            .iter()
            .find(|m| m.kind == Warden && !g.shield && m.sees)
            .or_else(|| members.iter().find(|m| m.sees && m.kind != Hound))
            .or_else(|| members.iter().find(|m| m.sees))
        else {
            if self.engaged && g.clock - self.contact > 2.4 {
                self.engaged = false;
                if let Some(m) = members.first() {
                    play(c, a, g, m.pos, "lost.ogg");
                }
            }
            return;
        };
        self.contact = g.clock;
        let boss = leader.kind == Warden;
        if members
            .iter()
            .any(|ally| ally.id != leader.id && leader.close_to(*ally))
            && (!self.engaged || boss && !self.leader)
            && g.clock - self.last_call > 1.5
        {
            play(
                c,
                a,
                g,
                leader.pos,
                if boss { "rally.ogg" } else { "alert.ogg" },
            );
            self.last_call = g.clock;
        }
        self.engaged = true;
        self.leader = boss;
    }

    pub(super) fn announce(
        &mut self,
        who: Member,
        g: &Game,
        c: &mut Commands,
        a: &AssetServer,
        paired: bool,
    ) {
        self.starts.push((who, g.clock));
        if paired && g.clock - self.last_call > 1.9 {
            play(
                c,
                a,
                g,
                who.pos,
                match who.kind {
                    Hound => "flank.ogg",
                    Warden => "rally.ogg",
                    _ => "cover.ogg",
                },
            );
            self.last_call = g.clock;
        }
    }
}
pub(super) struct Order {
    pub contact: bool,
    pub allow: bool,
    pub side: f32,
    pub approach: Option<Vec3>,
    pub teamed: bool,
    pub cover: bool,
}
/// True when a teammate would be caught in this shot. The squad changes
/// lanes instead of shooting through its own front rank.
fn blocks(p: Vec3, aim: Vec3, ally: Vec3) -> bool {
    let ray = aim - p;
    let t = ray.dot(ally - p) / ray.length_squared().max(0.001);
    t > 0.03 && t < 0.96 && (p + t * ray).distance(ally) < 1.03
}
pub(super) fn obstructed(me: Member, aim: Vec3, all: &[Member]) -> bool {
    all.iter()
        .any(|ally| me.id != ally.id && blocks(me.pos, aim, ally.pos))
}
pub(super) fn orders(
    me: Member,
    all: &[Member],
    g: &Game,
    comm: &Comms,
    default_side: f32,
) -> Order {
    let allies = || {
        all.iter()
            .copied()
            .filter(|m| m.id != me.id && m.close_to(me))
    };
    let teamed = allies().next().is_some();
    let report = !me.sees && allies().any(|m| m.sees);
    let contact = me.sees || report;
    let mut order = Order {
        contact,
        allow: me.sees,
        side: default_side,
        approach: None,
        teamed,
        cover: false,
    };
    if !teamed || !contact {
        return order;
    }
    let hound = me.kind == Hound;
    let busy = allies().filter(|m| m.attacking()).count();
    let hunter = allies().any(|m| m.kind == Hound && m.attacking());
    let suppressing = allies().any(|m| m.kind != Hound && m.attacking());
    // Only a direct sighting gives precise position and heading.
    let fix = if me.sees {
        g.pos
    } else {
        level::world(level::cell(g.pos))
    };
    let d = me.pos.distance(fix);
    order.cover = me.kind == Sentinel && (hunter || allies().any(|m| m.relocating));
    // Stagger releases. A ranged ally can pin the exit while a Hound winds up.
    let gap = if hound && suppressing {
        0.22
    } else if hunter {
        0.36
    } else {
        0.5
    };
    order.allow &= busy < 2
        && !comm
            .starts
            .iter()
            .any(|(who, t)| me.close_to(*who) && g.clock - t < gap);
    let aim = (fix - me.pos).with_y(0.).normalize_or_zero();
    let lateral = aim.cross(Vec3::Y);
    let closest = allies()
        .filter(|a| {
            if order.cover {
                a.relocating || a.kind == Hound && a.attacking()
            } else {
                a.kind == me.kind
            }
        })
        .min_by(|a, b| {
            a.pos
                .distance_squared(fix)
                .total_cmp(&b.pos.distance_squared(fix))
        })
        .or_else(|| allies().next())
        .unwrap();
    let offset = (closest.pos - me.pos).dot(lateral);
    if offset.abs() > 0.3 {
        order.side = -offset.signum();
    } else {
        order.side = if me.id.to_bits() < closest.id.to_bits() {
            1.
        } else {
            -1.
        };
    }
    if hound {
        let second = allies().any(|m| {
            m.kind == Hound && (m.attacking() || m.sees && m.ready && m.pos.distance(fix) + 0.6 < d)
        });
        order.allow &= !hunter && (!second || d < 3.);
        if (second || report || d > 7.5) && d < 22. {
            // Probe a real route on the opposite shoulder. Avoid the void,
            // closed bulkheads, props and disconnected floors.
            for span in [4.7, 3.2, 2.] {
                let advance = if me.sees {
                    g.velocity * 0.22
                } else {
                    Vec3::ZERO
                };
                let q = fix + advance - aim * 1.4 + lateral * span * order.side;
                let q = level::world(level::cell(q));
                if level::fits(q, 0.93, g.access())
                    && q.distance(me.pos) > 1.8
                    && q.distance(fix) < 7.5
                    && !allies().any(|ally| ally.pos.distance(q) < 1.85)
                    && level::corridor(q, fix, 0.72, g.access())
                {
                    order.approach = Some(q);
                    break;
                }
            }
        }
    } else {
        let blocked = obstructed(me, fix, all);
        if blocked && me.kind != Warden {
            order.allow = false;
            // Check both shoulders before committing to the sidestep.
            for span in [3.3, -3.3, 1.8, -1.8] {
                let across = me.pos + lateral * span * order.side;
                if level::fits(across, 0.88, g.access())
                    && level::corridor(me.pos, across, 0.88, g.access())
                    && level::visible(across, fix, g.access())
                    && !allies().any(|ally| {
                        blocks(across, fix, ally.pos) || ally.pos.distance(across) < 1.9
                    })
                {
                    order.approach = Some(across);
                    break;
                }
            }
        }
        // Give the Warden its first windup, then cover its recovery.
        if allies().any(|m| m.kind == Warden && m.ready && m.sees && m.pos.distance(fix) < 27.)
            && !g.shield
        {
            order.allow = false;
        }
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    fn unit(n: u32, kind: Kind, pos: Vec3) -> Member {
        Member {
            id: Entity::from_raw_u32(n).unwrap(),
            pos,
            kind,
            sees: true,
            phase: Phase::Hunt,
            ready: true,
            relocating: false,
        }
    }
    #[test]
    fn sentinel_covers_the_exit_opposite_a_retreating_ally() {
        let g = Game {
            pos: vec3(0., 1.75, 10.),
            ..default()
        };
        let guard = unit(1, Sentinel, vec3(0., 1.75, 0.));
        let mut ally = unit(2, Oracle, vec3(-6., 2., 1.));
        let comm = Comms::default();
        assert!(!orders(guard, &[guard, ally], &g, &comm, 1.).cover);
        ally.relocating = true;
        let left = orders(guard, &[guard, ally], &g, &comm, 1.);
        ally.pos.x = 6.;
        let right = orders(guard, &[guard, ally], &g, &comm, 1.);
        assert!(left.cover && right.cover && left.side * right.side < 0.);
    }

    #[test]
    fn shared_sighting_does_not_grant_a_shot_through_cover() {
        let g = Game {
            pos: vec3(0., 1.75, 10.),
            ..default()
        };
        let comm = Comms::default();
        let a = unit(1, Sentinel, vec3(1., 1.75, 3.));
        let mut b = unit(2, Hound, vec3(-3., 1., -1.));
        b.sees = false;
        let order = orders(b, &[a, b], &g, &comm, 1.);
        assert!(order.contact && !order.allow && order.approach.is_some());
        b.pos.x = 40.;
        assert!(!orders(b, &[a, b], &g, &comm, 1.).contact);
    }
    #[test]
    fn hound_covers_the_other_side_and_waits_for_partner() {
        let g = Game {
            clock: 3.,
            pos: vec3(0., 1.75, 10.),
            ..default()
        };
        let comm = Comms::default();
        let a = unit(1, Hound, vec3(2., 1., 5.));
        let mut b = unit(2, Hound, vec3(-2., 1., 5.));
        let first = orders(a, &[a, b], &g, &comm, 1.);
        let second = orders(b, &[a, b], &g, &comm, 1.);
        assert!(first.side * second.side < 0.);
        b.phase = Phase::Release;
        assert!(!orders(a, &[a, b], &g, &comm, 1.).allow);
    }
    #[test]
    fn only_nearby_attackers_reserve_the_next_opening() {
        let g = Game {
            clock: 3.,
            pos: vec3(0., 1.75, 10.),
            ..default()
        };
        let a = unit(1, Sentinel, vec3(4., 1.75, 1.));
        let b = unit(2, Hound, vec3(-2., 1., 5.));
        let mut comm = Comms::default();
        comm.starts
            .push((unit(3, Oracle, vec3(48., 1.75, 1.)), 2.95));
        assert!(orders(a, &[a, b], &g, &comm, 1.).allow);
        comm.starts.push((b, 2.95));
        assert!(!orders(a, &[a, b], &g, &comm, 1.).allow);
        let mut leader = unit(4, Warden, vec3(-6., 3., 0.));
        assert!(!orders(a, &[a, leader], &g, &Comms::default(), 1.).allow);
        leader.phase = Phase::Recover;
        leader.ready = false;
        assert!(orders(a, &[a, leader], &g, &Comms::default(), 1.).allow);
    }
    #[test]
    fn ranged_member_checks_fire_when_a_teammate_crosses() {
        let g = Game {
            clock: 3.,
            pos: vec3(0., 1.75, 10.),
            ..default()
        };
        let comm = Comms::default();
        let front = unit(1, Sentinel, vec3(0., 1.75, 6.));
        let rear = unit(2, Oracle, vec3(0., 2., 1.));
        assert!(!orders(rear, &[front, rear], &g, &comm, 1.).allow);
        assert!(orders(rear, &[rear], &g, &comm, 1.).allow);
    }
}
