use bevy::prelude::*;
use bevy::window::WindowPlugin;

mod config;
use config::*;

#[derive(Component)]
struct Player;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Game Jam Game".to_string(),
                    resolution: window_resolution(),
                    resizable: false,
                    ..default()
                }),
                ..default()
            }),
        )
        .add_systems(Startup, setup)
        .add_systems(Update, player_movement)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Transform::from_scale(Vec3::splat(PIXEL_SCALE as f32)),
        GlobalTransform::default(),
    ));

    commands.spawn((
        Sprite {
            color: Color::srgb(0.9, 0.2, 0.3),
            custom_size: Some(Vec2::new(16.0, 16.0)),
            ..default()
        },
        Transform::default(),
        GlobalTransform::default(),
        Player,
    ));
}


fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Player>>,
    time: Res<Time>,
) {
    let speed = 100.0;
    let mut direction = Vec2::ZERO;

    if keyboard.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }

    if direction != Vec2::ZERO {
        direction = direction.normalize();
    }

    for mut transform in &mut query {
        transform.translation +=
            (direction * speed * time.delta_secs()).extend(0.0);
    }
}
