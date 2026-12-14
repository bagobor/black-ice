//! What one monster has learned. Losing contact freezes the observation.
//! Subsequent turns use the last heading and the layout of the corridors.
use super::*;

#[derive(Clone, Copy)]
struct Sighting {
    at: Vec3,
    direction: Vec3,
    age: f32,
}

#[derive(Clone, Copy)]
enum Evasion {
    Move {
        step: Vec3,
        retreat: Vec3,
        hide: bool,
    },
    Wait(Vec3),
    Peek(Vec3),
}

#[derive(Default)]
pub(super) struct Mind {
    home: Option<Vec3>,
    trace: Option<Sighting>,
    sweep: Option<Vec3>,
    dodge: Option<Evasion>,
    timer: f32,
    rest: f32,
    pub(super) reacted: bool,
    pub(super) shifting: bool,
}

impl Mind {
    pub(super) fn alert(&self) -> bool {
        self.trace.is_some_and(|s| s.age < 1.15)
    }

    fn remember(&mut self, at: Vec3, direction: Vec3) {
        self.trace = Some(Sighting {
            at,
            direction: direction.with_y(0.).normalize_or_zero(),
            age: 0.,
        });
        self.sweep = None;
    }

    // When two hunters reach the same corner, split the search at the junction.
    fn check_corner(s: Sighting, p: Vec3, side: f32, open: level::Doors) -> Option<Vec3> {
        let here = level::cell(s.at);
        let inbound = (s.at - p).with_y(0.).normalize_or_zero();
        let right = inbound.cross(Vec3::Y) * side;
        let mut best = None;
        let mut highest = -1.2;
        for step in level::STEPS {
            let q = level::world(here + step);
            let dir = (q - s.at).with_y(0.).normalize_or_zero();
            let score = dir.dot(s.direction) + dir.dot(inbound) * 0.5 + dir.dot(right) * 0.84;
            if score > highest
                && level::fits(q, 0.9, open)
                && level::corridor(level::world(here), q, 0.88, open)
            {
                best = Some(q);
                highest = score;
            }
        }
        best
    }

    pub(super) fn investigate(
        &mut self,
        me: Member,
        g: &Game,
        reported: bool,
        side: f32,
        dt: f32,
    ) -> Vec3 {
        let home = *self.home.get_or_insert(me.pos);
        if me.sees {
            self.remember(g.pos, g.velocity);
        } else if reported {
            // Only the spotter has an exact track. The rest get the floor cell.
            self.remember(level::world(level::cell(g.pos)), Vec3::ZERO);
        } else if let Some((when, p)) = g.noise
            && when == g.clock
            && p.distance_squared(me.pos) < 17. * 17.
        {
            self.remember(level::world(level::cell(p)), Vec3::ZERO);
        } else if let Some(mut s) = self.trace {
            s.age += dt;
            if s.age >= 6.5 {
                self.trace = None;
                self.sweep = None;
            } else {
                self.trace = Some(s);
                if self.sweep.is_none() && s.age > 0.75 && me.pos.xz().distance(s.at.xz()) < 2.75 {
                    self.sweep = Self::check_corner(s, me.pos, side, g.access()).or(Some(s.at));
                }
            }
        }
        self.sweep
            .or_else(|| self.trace.map(|s| s.at))
            .unwrap_or(home)
    }

    // Seek an actual break in sight. In the open, slip sideways instead.
    fn sidestep(
        me: Member,
        foes: &[Member],
        player: Vec3,
        side: f32,
        open: level::Doors,
    ) -> Option<Evasion> {
        let away = (me.pos - player).with_y(0.).normalize_or_zero();
        let lateral = away.cross(Vec3::Y) * -side;
        let mut dodge = None;
        for sign in [1., -1.] {
            for (width, back) in [(2.65, 0.62), (4.3, 1.4), (1.48, 0.17)] {
                let mut q = me.pos + lateral * sign * width + away * back;
                q.y = ops::stairs(q) + me.kind.height();
                if !level::fits(q, 0.93, open)
                    || (q.y - me.pos.y).abs() > 1.6
                    || !level::corridor(me.pos, q, 0.91, open)
                    || foes
                        .iter()
                        .any(|other| other.id != me.id && other.pos.distance_squared(q) < 4.)
                {
                    continue;
                }
                let hide = me.kind != Hound && !level::visible(q, player, open);
                let plan = Evasion::Move {
                    step: q,
                    retreat: me.pos,
                    hide,
                };
                if hide {
                    return Some(plan);
                }
                dodge.get_or_insert(plan);
            }
        }
        dodge
    }

    pub(super) fn evasive_goal(
        &mut self,
        me: Member,
        foes: &[Member],
        g: &Game,
        side: f32,
        dt: f32,
    ) -> Option<Vec3> {
        self.timer -= dt;
        self.rest -= dt;
        if self.reacted && self.rest <= 0. && me.kind != Warden && me.phase == Hunt && me.sees {
            self.dodge = Self::sidestep(me, foes, g.pos, side, g.access());
            self.timer = 0.81;
            self.rest = 2.45;
        }
        self.reacted = false;
        self.shifting = false;
        let state = self.dodge?;
        let reached = |p: Vec3| me.pos.xz().distance_squared(p.xz()) < 0.4 * 0.4;
        let destination = match state {
            Evasion::Move {
                step,
                retreat,
                hide,
            } => {
                if self.timer <= 0. || reached(step) {
                    if hide && !me.sees {
                        self.dodge = Some(Evasion::Wait(retreat));
                        self.timer = 0.41;
                        return Some(me.pos);
                    }
                    self.dodge = None;
                    return None;
                }
                self.shifting = true;
                step
            }
            Evasion::Wait(retreat) => {
                if self.timer > 0. && !me.sees {
                    return Some(me.pos);
                }
                self.dodge = Some(Evasion::Peek(retreat));
                self.timer = 1.05;
                retreat
            }
            Evasion::Peek(retreat) => {
                if self.timer <= 0. || reached(retreat) || me.sees {
                    self.dodge = None;
                    return None;
                }
                retreat
            }
        };
        Some(destination)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn unit() -> Member {
        Member {
            id: Entity::from_raw_u32(1).unwrap(),
            pos: vec3(0., 1.8, 0.),
            kind: Sentinel,
            sees: false,
            phase: Hunt,
            ready: true,
            relocating: false,
        }
    }
    #[test]
    fn search_uses_a_frozen_sighting_then_returns_home() {
        let mut g = Game {
            pos: vec3(0., 1.75, 9.),
            ..default()
        };
        let mut m = Mind::default();
        let mut actor = unit();
        actor.sees = true;
        let last = m.investigate(actor, &g, false, 1., 0.);
        g.pos = vec3(9., 1.75, 6.);
        actor.sees = false;
        assert_eq!(m.investigate(actor, &g, false, 1., 1.), last);
        actor.pos = last;
        let corner = m.investigate(actor, &g, false, 1., 0.1);
        assert_ne!(corner, last);
        assert_ne!(corner, g.pos);
        assert_eq!(m.investigate(actor, &g, false, 1., 6.), unit().pos);
    }
    #[test]
    fn loud_actions_give_one_coarse_fix_without_tracking() {
        let p = vec3(1., 1.75, 9.);
        let mut g = Game {
            noise: Some((1., p)),
            clock: 1.,
            ..default()
        };
        let mut m = Mind::default();
        let fix = m.investigate(unit(), &g, false, 1., 0.03);
        assert_eq!(fix, level::world(level::cell(p)));
        g.clock += 0.03;
        g.pos.x += 5.;
        assert_eq!(m.investigate(unit(), &g, false, 1., 0.03), fix);
    }
    #[test]
    fn a_dodge_respects_other_monsters_and_has_a_cooldown() {
        let mut me = unit();
        me.sees = true;
        let g = Game {
            pos: vec3(0., 1.75, 9.),
            ..default()
        };
        let mut m = Mind {
            reacted: true,
            ..default()
        };
        let q = m.evasive_goal(me, &[me], &g, 1., 0.03).unwrap();
        assert!(level::fits(q, 0.93, g.access()));
        let ally = Member {
            id: Entity::from_raw_u32(2).unwrap(),
            pos: q,
            ..me
        };
        let alternate = Mind::sidestep(me, &[me, ally], g.pos, 1., g.access());
        assert!(!matches!(alternate,Some(Evasion::Move{step,..}) if step==q));
        me.pos = q;
        m.reacted = true;
        assert_eq!(m.evasive_goal(me, &[me], &g, 1., 0.03), None);
    }
}
