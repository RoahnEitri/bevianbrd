use bevy::prelude::*;

const BACKGROUND_COLOR: Color = Color::srgb(0.7, 0.75, 0.85);

pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(BACKGROUND_COLOR))
        .add_plugins(
            DefaultPlugins
                //.set(AssetPlugin {
                //    // Podobno bez tego nie uda się skompilować na web.
                //    // Problemy z meta plikami
                //    meta_check: bevy::asset::AssetMetaCheck::Never,
                //    ..default()
                //})

                // Dla perfekcyjnych pixeli w obrazkach
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        name: Some("bevian_app".into()),
                        resizable: true,
                        resolution: (1200, 900).into(),
                        ..default()
                    }),
                    ..default()
                }),
        );
}
