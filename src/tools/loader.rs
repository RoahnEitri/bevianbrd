// Slightly modified version from bevy_new_2d
// https://github.com/TheBevyFlock/bevy_new_2d

//! A high-level way to load collections of asset handles as resources.

use std::{collections::VecDeque, marker::PhantomData};

use bevy::{asset::{AssetLoader, AssetPath, LoadContext, RecursiveDependencyLoadState, io::Reader}, prelude::*};
use serde::de::DeserializeOwned;

use crate::tools::saver::TomlData;

pub(super) fn plugin(app: &mut App) {
    app
        .init_resource::<ResourceHandles>()
        .add_systems(
            PreUpdate,
            load_resource_assets.run_if(|handles: Res<ResourceHandles>| !handles.is_all_done()),
    );
}

#[derive(TypePath)]
pub struct TomlAssetLoader<T>(PhantomData<fn() -> T>);

impl<T: Asset + DeserializeOwned> AssetLoader for TomlAssetLoader<T> {
    type Asset = T;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let text = std::str::from_utf8(&bytes)?;
        Ok(toml::from_str::<T>(text)?)
    }

    fn extensions(&self) -> &[&str] {
        &["toml"]
    }
}

pub trait LoadResource {
    /// This will load the [`Resource`] as an [`Asset`]. When all of its asset dependencies
    /// have been loaded, it will be inserted as a resource. This ensures that the resource only
    /// exists when the assets are ready.
    fn load_resource<T: Resource + Asset + Clone + FromWorld>(&mut self) -> &mut Self;

    // Loads toml data
    fn load_toml_resource<T: Resource + Asset + Clone + Default + DeserializeOwned>(
        &mut self,
        path: impl Into<AssetPath<'static>>,
    ) -> &mut Self;

    // Loads toml data that can later be saved
    fn load_toml_data<T: TomlData>(&mut self) -> &mut Self {
        self.load_toml_resource::<T>(T::PATH)
    }
}

impl LoadResource for App {
    fn load_resource<T: Resource + Asset + Clone + FromWorld>(&mut self) -> &mut Self {
        self.init_asset::<T>();
        let world = self.world_mut();
        let value = T::from_world(world);
        let assets = world.resource::<AssetServer>();
        let handle = assets.add(value);
        let mut handles = world.resource_mut::<ResourceHandles>();
        handles
            .waiting
            .push_back(WaitingResource {
            handle: handle.untyped(),
            keep_asset_alive: true,
            insert_fn: |world, handle, _failed| {
                let assets = world.resource::<Assets<T>>();
                if let Some(value) = assets.get(handle.id().typed::<T>()) {
                    world.insert_resource(value.clone());
                }
            },
        });
        self
    }

    fn load_toml_resource<T: Resource + Asset + Clone + Default + DeserializeOwned> (
        &mut self,
        path: impl Into<AssetPath<'static>>,
    ) -> &mut Self {
        self.init_asset::<T>()
            .register_asset_loader(TomlAssetLoader::<T>(PhantomData));

        let world = self.world_mut();
        let handle: Handle<T> = world.resource::<AssetServer>().load(path);
        let mut handles = world.resource_mut::<ResourceHandles>();
        handles
            .waiting
            .push_back(WaitingResource {
            handle: handle.untyped(),
            keep_asset_alive: false,
            insert_fn: |world, handle, failed| {
                if failed {
                    world.insert_resource(T::default());
                    return;
                }
                let assets = world.resource::<Assets<T>>();
                if let Some(value) = assets.get(handle.id().typed::<T>()) {
                    world.insert_resource(value.clone());
                }
            },
        });
        self
    }
}

/// A function that inserts a loaded resource.
type InsertLoadedResource = fn(&mut World, &UntypedHandle, bool);

struct WaitingResource {
    handle: UntypedHandle,
    keep_asset_alive: bool,
    insert_fn: InsertLoadedResource,
}

#[derive(Resource, Default)]
pub struct ResourceHandles {
    // Use a queue for waiting assets so they can be cycled through and moved to
    // `finished` one at a time.
    waiting: VecDeque<WaitingResource>,
    finished: Vec<UntypedHandle>,
}

impl ResourceHandles {
    /// Returns true if all requested [`Asset`]s have finished loading and are available as [`Resource`]s.
    pub fn is_all_done(&self) -> bool {
        self.waiting.is_empty()
    }
}

fn load_resource_assets(world: &mut World) {
    world.resource_scope(|world, mut resource_handles: Mut<ResourceHandles>| {
        world.resource_scope(|world, assets: Mut<AssetServer>| {
            for _ in 0..resource_handles.waiting.len() {
                let item = resource_handles.waiting.pop_front().unwrap();
                match assets.get_recursive_dependency_load_state(item.handle.id()) {
                    Some(RecursiveDependencyLoadState::Loaded) => {
                        (item.insert_fn)(world, &item.handle, false);
                        if item.keep_asset_alive {
                            resource_handles.finished.push(item.handle);
                        }
                    }
                    Some(RecursiveDependencyLoadState::Failed(err)) => {
                        warn!("Failed to load {:?}: {err:?}; using Default", item.handle.path());
                        (item.insert_fn)(world, &item.handle, true);
                    }
                    _ => {
                        resource_handles.waiting.push_back(item);
                    }
                }
            }
        });
    });
}
