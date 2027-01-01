use avian2d::prelude::*;
use bevy::{
    input::keyboard::Key,
    prelude::*,
    window::{MonitorSelection, PrimaryWindow, Window, WindowMode, WindowPlugin},
};

// represents the playable spaceship
#[derive(Component)]
struct Spaceship;

// represents the falling asteroids

// defines the velocity of the asteroids
// #[derive(Component)]
// struct Velocity(Vec2);

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // spawns the 2d camera
    commands.spawn(Camera2d);

    // spawn background
    commands.spawn((
        Sprite {
            image: asset_server.load("background.png"),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -1.0), // kept behind the spaceship via z axis
    ));

    // spawns spaceship
    commands.spawn((
        Spaceship,
        // velocity(Vec2::ZERO),
        Sprite {
            image: asset_server.load("spaceship.png"),
            ..default()
        },
        // splat just gets multiplied to the xyz values like x * splat
        Transform::from_xyz(0.0, -250.0, 0.0).with_scale(Vec3::splat(2.0)),
    )); // omg! look at these brackets

    // spawns a single asteroid
    commands.spawn((
        Sprite {
            image: asset_server.load("asteroid.png"),
            ..default()
        },
        Transform::from_xyz(0.0, 450.0, 1.0).with_scale(Vec3::splat(0.5)),
    ));
}

fn move_spaceship(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut spaceship: Single<&mut Transform, With<Spaceship>>,
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    // Give the Spaceship a Collision Element"
    const SPACESHIP_SPEED: f32 = 400.0;

    let mut direction = Vec2::ZERO;

    if keyboard_input.pressed(KeyCode::ArrowLeft) || keyboard_input.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::ArrowRight) || keyboard_input.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }
    if keyboard_input.pressed(KeyCode::ArrowUp) || keyboard_input.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }
    if keyboard_input.pressed(KeyCode::ArrowDown) || keyboard_input.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }
    // Does the vector normalization so the speed even with diagonal velocity is same in all directions
    if direction != Vec2::ZERO {
        direction = direction.normalize();
    }

    spaceship.translation += direction.extend(0.0) * SPACESHIP_SPEED * time.delta_secs();

    // Getting the Window Dimensions
    let window_size = Vec2::new(window.width(), window.height());

    // Assuming the Spaceship is in the Centre when the Game is starting
    let half_size = window_size / 2.0;

    // Clamp spaceship position
    spaceship.translation.x = spaceship.translation.x.clamp(-half_size.x, half_size.x);
    spaceship.translation.y = spaceship.translation.y.clamp(-half_size.y, half_size.y);
}

fn spawn_asteroids() {
    todo!(
        "0. Give the Asteroids a Collision Box
         1. Make the Asteroids come towards the Spaceship by reducing the Y Axis.
         2. Make the Asteroid despawn when it touches the Border of the Screen.
         3. Make the Asteroids summon randomly in an X Level"
    );
}

// Exits the application if escape key is pressed
fn exit_on_esc(keyboard_input: Res<ButtonInput<Key>>, mut app_exit_events: MessageWriter<AppExit>) {
    if keyboard_input.just_pressed(Key::Escape) {
        app_exit_events.write(AppExit::Success);
    }
}

fn main() {
    // If you need to read this, you are lazier than me
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Update, (move_spaceship, exit_on_esc))
        .add_systems(Startup, setup)
        .run();
}
