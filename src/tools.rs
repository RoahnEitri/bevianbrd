use bevy::app::Plugin;

pub(crate) mod loader;
pub(crate) mod saver;
pub(crate) mod ui;
mod window;

pub struct ToolsPlugin;

impl Plugin for ToolsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app
            .add_plugins(window::plugin)
            .add_plugins(loader::plugin)
            .add_plugins(saver::plugin);
    }
}
