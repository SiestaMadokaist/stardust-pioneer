use bevy::prelude::*;

use crate::deltatime::DeltaTime;

#[derive(Component)]
pub struct Movement {
    dx: f32,
    dy: f32,
    dz: f32,
    speed: Speed,
    magnitude: f32,
}

impl Movement {
    pub fn speed(&self) -> Speed {
        self.speed
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum MoveStep {
    Direction,
    Perform,
}

#[derive(Clone, Copy)]
pub struct Speed(pub f32);

pub struct MovementPlugin;
impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(Update, MoveStep::Direction.before(MoveStep::Perform))
            .add_systems(Update, apply_movement.in_set(MoveStep::Perform));
    }
}

const MAGNITUDE_THRESHOLD: f32 = 0.00001;

impl Movement {
    pub fn init(speed: Speed) -> Self {
        Self::new3(speed, 0., 0., 0.)
    }

    pub fn new2(speed: Speed, dx: f32, dy: f32) -> Self {
        Self::new3(speed, dx, dy, 0.)
    }

    pub fn new3(speed: Speed, dx: f32, dy: f32, dz: f32) -> Self {
        let magnitude = f32::sqrt(dx * dx + dy * dy + dz * dz);
        Self {
            dx,
            dy,
            dz,
            speed,
            magnitude,
        }
    }

    fn normalize(&self, d: f32) -> f32 {
        if self.magnitude < MAGNITUDE_THRESHOLD {
            return 0.;
        }
        d / self.magnitude
    }

    fn nx(&self) -> f32 {
        self.normalize(self.dx)
    }

    fn ny(&self) -> f32 {
        self.normalize(self.dy)
    }

    fn nz(&self) -> f32 {
        self.normalize(self.dz)
    }

    pub fn translate(&self, origin: Vec3, dt: DeltaTime) -> Vec3 {
        let speed = &self.speed;
        let delta: f32 = dt.into();
        let multiplier: f32 = speed.0 * delta;
        let magnitude = self.magnitude;
        if magnitude < MAGNITUDE_THRESHOLD {
            return origin;
        }
        let dx = self.nx() * multiplier;
        let dy = self.ny() * multiplier;
        let dz = self.nz() * multiplier;
        Vec3 {
            x: origin.x + dx,
            y: origin.y + dy,
            z: origin.z + dz,
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    fn testcases() -> [(Movement, (f32, f32, f32)); 5] {
        [
            // movement, (deltatime, magnitude, distance)
            (Movement::new2(Speed(100.), 1., 1.), (1., 1.414, 100.)),
            (Movement::new2(Speed(100.), 1., 0.), (2., 1., 200.)),
            (Movement::new2(Speed(150.), 1., 1.), (1., 1., 150.)),
            (Movement::new2(Speed(180.), 0.6, -0.8), (1.5, 1., 270.)),
            (Movement::new2(Speed(180.), -0.6, -0.8), (1.5, 1., 270.)),
        ]
    }

    fn around(actual: f32, target: f32, percent_tolerance: f32) -> bool {
        let upperbound = target * (1. + percent_tolerance);
        let lowerbound = target * (1. - percent_tolerance);
        println!("{} < {} < {}", lowerbound, actual, upperbound);
        if f32::abs(actual) > f32::abs(upperbound) {
            return false;
        }
        if f32::abs(actual) < f32::abs(lowerbound) {
            return false;
        }
        return true;
    }

    #[test]
    fn test_movement() {
        let test = testcases();
        let tolerance = 0.001;
        for (movement, (dt, e_magnitude, e_distance)) in test {
            println!("");
            assert!(around(movement.magnitude, e_magnitude, 1.0));
            let origin = Vec3::new(10., 320., 100.);
            let after = movement.translate(origin, DeltaTime::new(dt));
            let distance = origin.distance(after);
            assert!(around(distance, e_distance, tolerance));
            let dx = after.x - origin.x;
            let edx = movement.nx() * distance;
            println!("dx: {}; edx: {} ", dx, edx);
            assert!(around(dx, edx, 0.1));
            let dy = after.y - origin.y;
            let edy = movement.ny() * distance;
            println!("dy: {}; edy: {} ", dy, edy);
            assert!(around(dy, movement.ny() * distance, tolerance));
        }
    }
}

fn apply_movement(mut query: Query<(&Movement, &mut Transform)>, time: Res<Time>) {
    let single = query.get_single_mut();
    match single {
        Err(_) => {}
        Ok((movement, mut transformation)) => {
            transformation.translation =
                movement.translate(transformation.translation, time.into());
        }
    }
}
