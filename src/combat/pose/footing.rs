//! Keep claws still through the weight-bearing part of each stride. The lower
//! joint turns relative to its parent, so neither segment needs to stretch.
use super::*;

#[derive(Default)]
pub(crate) struct Leg {
    links: [Option<(Entity, Vec3)>; 3],
    plant: Option<Vec3>,
    returning: bool,
}

impl Leg {
    pub(super) fn bind(&mut self, link: usize, entity: Entity, offset: Vec3) {
        self.links[link] = Some((entity, offset));
    }

    pub(super) fn solve(
        &mut self,
        index: usize,
        root: &Transform,
        body: Quat,
        b: &hunt::Brain,
    ) -> Option<[(Entity, Quat); 3]> {
        let [Some((hip, origin)), Some((knee, thigh)), Some((foot, shin))] = self.links else {
            return None;
        };
        let side = if index < 4 { -1. } else { 1. };
        let pair = (index % 4) as f32;
        let fore = 1. - pair * 2. / 3.;
        let front = root.rotation * Vec3::Z;
        let heading = Quat::from_rotation_y(front.x.atan2(front.z));
        let rest = origin + thigh + shin;
        let mut toe = heading;
        let target = if b.leaping() || root.scale.y < 0.9 {
            self.plant = None;
            let arc = (PI * b.progress()).sin();
            let reach = if b.variant { 0.63 } else { 0.39 };
            toe = root.rotation * rotation(0.56 * arc, -side * 0.18 * arc, 0.);
            rest + vec3(-side * 0.13, 0.27 - fore * 0.18, fore * reach) * arc
        } else {
            let phase = (b.stride / TAU + pair * 0.53 + if side < 0. { 0.5 } else { 0. }).fract();
            let center = root.translation + heading * rest.with_y(0.);
            let direction = b.velocity.with_y(0.).normalize_or_zero() * b.moving;
            let (step, lift) = self.step(center, direction, phase);
            let mut step = self.brace(center, heading * Vec3::X * side, step, lift);
            let tile = level::cell(step);
            if !level::tile(tile.x, tile.y) {
                // Pull a probing foot back from a gap or a bulkhead.
                step = root.translation.lerp(step, 0.55);
            }
            let floor = ops::stairs(step);
            step.y = floor + 0.12 * root.scale.y + lift * 0.235;
            toe *= Quat::from_rotation_x(0.5 * lift);
            (root.rotation.inverse() * (step - root.translation)) / root.scale
        };
        let goal = body.inverse() * target - origin;
        let (upper, lower) = bend(thigh, shin, goal);
        let sole = (root.rotation * body * upper * lower).inverse() * toe;
        Some([(hip, upper), (knee, lower), (foot, sole)])
    }

    // A sharp turn after a missed leap can carry the chest over a planted
    // claw. Release that foothold at the edge of its reach. On the return
    // stroke the claw sweeps around the adjacent foot.
    fn brace(&mut self, center: Vec3, outward: Vec3, point: Vec3, lift: f32) -> Vec3 {
        let offset = (point - center).with_y(0.).clamp_length_max(0.67);
        let correction = (-0.34 - offset.dot(outward)).max(0.);
        let safe = center + offset + outward * correction;
        if !self.returning {
            self.plant = Some(safe);
        }
        safe + outward * (0.15 * lift)
    }

    fn step(&mut self, center: Vec3, travel: Vec3, phase: f32) -> (Vec3, f32) {
        // Hunt advances the gait by 3.4 radians per metre. Project the next
        // foothold half a stance ahead, bringing the claw to rest on contact.
        const STRIDE: f32 = TAU / 3.4;
        const STANCE: f32 = 0.54;
        let current = center + travel * ((STANCE * 0.5 - phase) * STRIDE);
        let pin = self.plant.get_or_insert(current);
        let touchdown = phase < STANCE && self.returning;
        self.returning = phase >= STANCE;
        if touchdown {
            *pin = current;
        }
        if !self.returning {
            return (*pin, 0.);
        }
        let t = (phase - STANCE) / (1. - STANCE);
        let goal = center + travel * ((1. - phase + STANCE * 0.5) * STRIDE);
        let point = pin.lerp(goal, ease(t));
        let lift = (PI * t).sin().powi(2) * travel.length();
        (point, lift)
    }
}

// The cosine rule gives the distance along the hip-to-claw line. Projecting
// the rest knee onto the normal plane keeps the hinge on its original side.
fn bend(thigh: Vec3, shin: Vec3, goal: Vec3) -> (Quat, Quat) {
    let a = thigh.length();
    let b = shin.length();
    let distance = goal.length().clamp((a - b).abs() + 0.0001, a + b - 0.0001);
    let axis = goal.try_normalize().unwrap_or(Vec3::NEG_Y);
    let along = (a * a - b * b + distance * distance) / (2. * distance);
    let pole = (thigh - axis * thigh.dot(axis))
        .try_normalize()
        .unwrap_or_else(|| axis.any_orthonormal_vector());
    let knee = axis * along + pole * (a * a - along * along).max(0.).sqrt();
    let hip = Quat::from_rotation_arc(thigh.normalize(), knee.normalize());
    let lower = Quat::from_rotation_arc(shin.normalize(), (axis * distance - knee).normalize());
    (hip, hip.inverse() * lower)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_support_foot_stays_planted_and_releases_into_a_new_stance() {
        let mut leg = Leg::default();
        let stride = TAU / 3.4;
        let point = |t: f32| Vec3::Z * t * stride;
        let (first, _) = leg.step(point(0.), Vec3::Z, 0.);
        for phase in [0.07, 0.24, 0.52] {
            assert_eq!(leg.step(point(phase), Vec3::Z, phase), (first, 0.));
        }
        assert!(leg.step(point(0.76), Vec3::Z, 0.76).1 > 0.97);
        let (next, lift) = leg.step(point(1.), Vec3::Z, 0.);
        assert_eq!(lift, 0.);
        assert!((next.distance(first) - stride).abs() < 0.001);
    }

    #[test]
    fn turning_away_from_a_missed_leap_releases_the_crossed_foot() {
        let mut leg = Leg::default();
        for side in [-1., 1.] {
            let outward = Vec3::X * side;
            let center = outward * 0.86;
            let reset = leg.brace(center, outward, -center, 0.);
            assert!(reset.dot(outward) >= 0.51);
            assert_eq!(leg.plant, Some(reset));
            let lifted = leg.brace(center, outward, center, 1.);
            assert!(lifted.dot(outward) > center.dot(outward));
        }
    }

    #[test]
    fn two_bone_solution_reaches_a_step_without_changing_segment_lengths() {
        let a = vec3(0.52, 0.24, 0.11);
        let b = vec3(0.14, -1.05, 0.23);
        for side in [-1., 1.] {
            for height in [-0.32, 0., 0.32] {
                let target = vec3(side * 0.73, -0.81 + height, 0.37);
                let (hip, knee) = bend(a.with_x(a.x * side), b.with_x(b.x * side), target);
                let actual = hip * (a.with_x(a.x * side) + knee * b.with_x(b.x * side));
                assert!(actual.distance(target) < 0.001);
            }
        }
        for target in [Vec3::ZERO, a, Vec3::Z * 10.] {
            let (hip, knee) = bend(a, b, target);
            assert!(hip.is_normalized() && knee.is_normalized());
        }
    }
}
