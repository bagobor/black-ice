//! Local cues follow the camera's ears. Keep a useful warning at long range
//! and roll off cues originating on the other side of a wall.
use super::*;
use bevy::audio::SpatialScale;

// Leave space for the score when several attack cues overlap.
pub const EFFECT_GAIN: f32 = 0.78;
pub fn play(c: &mut Commands, a: &AssetServer, g: &Game, p: Vec3, file: &'static str) {
    let d = p.distance(g.pos);
    if d > 47. {
        return;
    }
    let gain = match file {
        "bolt.ogg" => 0.45,
        "claws.ogg" => 0.32,
        "land.ogg" => 0.42,
        "rake.ogg" => 0.54,
        "implode.ogg" => 0.44,
        "wave.ogg" => 0.71,
        "grate.ogg" | "splash.ogg" | "step.ogg" => 0.27,
        "rupture.ogg" => 0.48,
        "ricochet.ogg" => 0.26,
        "alert.ogg" | "cover.ogg" | "flank.ogg" | "lost.ogg" => 0.47,
        "steam.ogg" => 0.41,
        "impact.ogg" | "rally.ogg" => 0.79,
        _ => 0.6,
    };
    let wall = if level::visible(g.pos, p, g.access().bare()) {
        1.
    } else {
        0.54
    };
    let pitch = 1. + 0.045 * (g.clock * 19. + p.x).sin();
    c.spawn((
        Transform::from_translation(p),
        AudioPlayer::new(a.load(file)),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(EFFECT_GAIN * gain * wall))
            .with_speed(pitch)
            .with_spatial(true)
            .with_spatial_scale(SpatialScale::new(0.053)),
    ));
}
