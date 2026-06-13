use bevy::prelude::*;
pub struct DeltaTime(f32);
impl DeltaTime {
    pub fn new(a: f32) -> Self {
        Self(a)
    }
}
impl From<DeltaTime> for f32 {
    fn from(value: DeltaTime) -> Self {
        value.0
    }
}
impl From<Res<'_, Time>> for DeltaTime {
    fn from(value: Res<Time>) -> Self {
        Self(value.delta_secs())
    }
}
