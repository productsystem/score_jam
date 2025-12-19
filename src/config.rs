use bevy::window::WindowResolution;

pub const GAME_WIDTH: u32 = 320;
pub const GAME_HEIGHT: u32 = 180;

pub const PIXEL_SCALE: u32 = 4;

pub fn window_resolution() -> WindowResolution {
    WindowResolution::new(
        GAME_WIDTH * PIXEL_SCALE,
        GAME_HEIGHT * PIXEL_SCALE,
    )
}
