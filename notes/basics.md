<h1 align=center><span style="font-size:48px">Basics</span></h1>


## ECS

### Explanation
Entity Component System (ECS) is an architecture pattern that works based on 3 things, as defined in the name. **Entities** are objects we work on. In game it may be a Player, a Vehicle or a Button. Entities are made up from Components. So a Player entity may be composed of `{Health(f32), Position, HitBox, FieldOfView}`. In Bevy Components are realised as Enums or Structs. So **Components** are building blocks that define Entities. **Systems** are changes that we apply on entities based on component. As example we can make system that moves all entities, that possess defined Component, every tick.

### Example
```Rust

// We can derive Component for struct
#[derive(Component, Clone, Default)]
struct Player;

#[derive(Component, Clone, Default)]
struct Health(u32);

// This system is called once
// to create new entity
fn setup(mut commands: Commands) {
    // Here we build an entity from two above defined componenets and
    // one defined by Bevy.
    commands.spawn((
        Player,
        Health(150),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

// system that queries entities with Player and Transform Componenets
// and change position to the right by 1.0
fn move_all(query: Query<&mut Transform, With<Player>>) {
    for mut player_pos in query {
        player_pos.translation.x += 0.2;
    }
}
```

## App

### Explanation
App is access point for bevy features. It allows us to:
- call Systems at defined times / intervals
- add plugins
- interact with ECS stuff
- access World

### Example
```Rust
fn main() {
    App::new()
        // Default plugins that initialize things like renderer, ui, audio and more
        .add_plugins(DefaultPlugins)
        // Systems we defined above
        .add_systems(Startup, setup)
        .add_systems(Update, move_all)
        .run();
}
```

## Query

### Explanation
Queries allow us to read/modify components of Entities. It queries all entities that have matching components and return them or reference to them. You can also add `With<Foo>` inside query, if you want the entity to have such comonent, but don't require to read/change it. So for example `Query<&Health, With<Player>>` would return reference for health component / struct / enum for all entites that possess both `Health` and `Player`. For us to get mutable reference `Query<&mut Health, With<Player>>` would be needed.

### Example
```Rust
// Changes player vertical position based on wind
fn apply_velocity(
    players: Query<&mut Transform, With<Player>>,
    wind: Res<VerticalWind>,
) {
    for mut player in players {
        player.translation.y += wind.0 as f32;
    }
}

// Changes wind in some pattern
fn change_wind(
    mut wind: ResMut<VerticalWind>,
    mut wind_change: ResMut<WindChange>,
) {
    const MIN_WIND: i16 = -10 + 1;
    const MAX_WIND: i16 =  10;
    match wind.0 {
        ..MIN_WIND => { wind_change.0 = 1; wind.0 += wind_change.0; }
        MIN_WIND..MAX_WIND => { wind.0 += wind_change.0; }
        MAX_WIND.. => { wind_change.0 = -1; wind.0 += wind_change.0; }
    }
}
```


## Resources

### Explanation
Resources are global data that can be easily accessed as shown in example above. They are safe global variable that Bevy handle for us.

### Example
```Rust
#[derive(Resource)]
struct VerticalWind(i16);

#[derive(Resource)]
struct WindChange(i16);

// For inserting resources
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, move_all)
        .insert_resource(VerticalWind(0))
        .insert_resource(WindChange(1))
        .run();
}
```

## Plugins

### Explanation
Plugins are tools for encapluslation. They help with organizing code and are good ways to test new features / fixes. You can group changes on App and turn all of them into a plugin.

### Example
```Rust
struct MyPlugin;

impl Plugin for MyPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_plugins(DefaultPlugins)
            .add_systems(Startup, setup)
            .add_systems(Update, move_all)
            .insert_resource(VerticalWind(0))
            .insert_resource(WindChange(1))
            // chaining systems make them execute in such order
            .add_systems(Update, (apply_velocity, change_wind).chain());
    }
}

// Alternatively you can also write plugin as
fn my_plugin(app: &mut App) {
    app
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, move_all)
        .insert_resource(VerticalWind(0))
        .insert_resource(WindChange(1))
        .add_systems(Update, (apply_velocity, change_wind).chain());
}


// Now we can simply add this plugin in main
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MyPlugin)
        // or
        .add_plugins(my_plugin)
        .run();
}
```

## Conslusion

Even after writing all that code above, you still wouldn't see anything, as Player has no defined shape and we haven't spawned a camera. Those are easy to fix.

### Final code

If there are no problems, you should get red b
```Rust
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MyPlugin)
        .run();
}


#[derive(Component, Clone, Default)]
struct Player;

#[derive(Component, Clone, Default)]
struct Health(u32);

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        Player,
        Health(150),
        Transform::from_xyz(0.0, 0.0, 0.0),
        // To see player in any way, we can display it as Circle
        Mesh2d(meshes.add(Circle::new(40.0))),
        MeshMaterial2d(materials.add(Color::srgb(0.8, 0.3, 0.3))),
    ));

    // Camera is also needed to see what is rendered
    // By default it spawns at (0,0)
    commands.spawn(Camera2d);
}

fn move_all(query: Query<&mut Transform, With<Player>>) {
    for mut player_pos in query {
        player_pos.translation.x += 0.2;
    }
}


#[derive(Resource)]
struct VerticalWind(i16);

#[derive(Resource)]
struct WindChange(i16);

fn apply_velocity(
    players: Query<&mut Transform, With<Player>>,
    wind: Res<VerticalWind>,
) {
    for mut player in players {
        player.translation.y += wind.0 as f32;
    }
}

fn change_wind(
    mut wind: ResMut<VerticalWind>,
    mut wind_change: ResMut<WindChange>,
) {
    const MIN_WIND: i16 = -10 + 1;
    const MAX_WIND: i16 =  10;
    match wind.0 {
        ..MIN_WIND => { wind_change.0 = 1; wind.0 += wind_change.0; }
        MIN_WIND..MAX_WIND => { wind.0 += wind_change.0; }
        MAX_WIND.. => { wind_change.0 = -1; wind.0 += wind_change.0; }
    }
}

struct MyPlugin;
impl Plugin for MyPlugin {
    fn build(&self, app: &mut App) {
        app
                    .add_systems(Startup, setup)
            .add_systems(Update, move_all)
            .insert_resource(VerticalWind(0))
            .insert_resource(WindChange(1))
            .add_systems(Update, (apply_velocity, change_wind).chain());
    }
}
```


Using helpful resoures from README, some things to tinker with and try:
- add new player with different `Transform` parameters
- replace player's `Mesh2d` and `MeshMaterial2d` with `Sprite` and give it some image
- make player teleport to the left edge of screen after went off screen from the right

  _Hint: check `Window` and `PrimaryWindow`_
- add UI that counts how many times player teleported to the left
