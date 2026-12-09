use std::{ffi::OsString, fs, path::{Path, PathBuf}};

use bevy::{
    prelude::*,
    tasks::{IoTaskPool, Task, block_on, poll_once},
};
use serde::{Serialize, de::DeserializeOwned};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<SaveHandles>()
        .add_systems(
            PreUpdate,
            poll_save_tasks.run_if(|handles: Res<SaveHandles>| !handles.is_all_done()),
    );
}

pub trait TomlData: Resource + Asset + Serialize + DeserializeOwned + Clone + Default {
    /// Path relative to the "assets/" folder
    const PATH: &'static str;

    fn disk_path() -> PathBuf {
        let base = if cfg!(debug_assertions) {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        } else {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(Path::to_path_buf))
                .unwrap_or_default()
        };
        base.join("assets").join(Self::PATH)
    }

    fn save_to_disk(&self) -> Result<(), String> {
        let path = Self::disk_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }

        let content = toml::to_string_pretty(self).map_err(|e| e.to_string())?;

        // Append `.tmp` directly so filenames with multiple dots or no extension work cleanly
        let mut tmp: OsString = path.as_os_str().to_os_string();
        tmp.push(".tmp");
        let tmp_path = PathBuf::from(tmp);

        fs::write(&tmp_path, content).map_err(|e| e.to_string())?;
        fs::rename(&tmp_path, &path).map_err(|e| e.to_string())
    }
}

pub trait SaveResource {
    fn save_on_exit<T: TomlData>(&mut self, exit_state: impl States) -> &mut Self;
}

impl SaveResource for App {
    fn save_on_exit<T: TomlData>(&mut self, exit_state: impl States) -> &mut Self {
        self.add_systems(
            OnEnter(exit_state),
            |data: Option<Res<T>>, mut handles: ResMut<SaveHandles>| {
                // `Option<Res<T>>` ensures quitting during Splash before loading
                // finishes will not panic or overwrite existing files with defaults.
                if let Some(data) = data {
                    let snapshot = data.clone();
                    let task = IoTaskPool::get().spawn(async move { snapshot.save_to_disk() });
                    handles.pending.push(task);
                }
            },
        )
    }
}

#[derive(Resource, Default)]
pub struct SaveHandles {
    pending: Vec<Task<Result<(), String>>>,
}

impl SaveHandles {
    /// Returns true when all queued save tasks have finished writing to disk.
    pub fn is_all_done(&self) -> bool {
        self.pending.is_empty()
    }
}

fn poll_save_tasks(mut save_handles: ResMut<SaveHandles>) {
    save_handles.pending.retain_mut(|task| match block_on(poll_once(task)) {
        Some(Ok(())) => false,
        Some(Err(err)) => {
            error!("Failed to save data: {err}");
            false
        }
        None => true,
    });
}