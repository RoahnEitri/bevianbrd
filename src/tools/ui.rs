// Move UI part of lib.rs here, and later remove lib.rs
use bevy::picking::hover::Hovered;
use bevy::{image::TextureAtlasTemplate, prelude::*};
use bevy::ui_widgets::Button;

pub const TEXT_COLOR: Color = Color::srgb(0.18, 0.18, 0.18);


// BSN scalable node
pub fn nine_slice_panel(img_px: f32, scale: f32, img: Handle<Image>) -> impl Scene {
    bsn! {
        Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }

        ImageNode {
            image: img,

            image_mode: NodeImageMode::Sliced(TextureSlicer {
                // size of corners in pixels
                border: BorderRect::all(img_px),

                center_scale_mode: SliceScaleMode::Stretch,
                sides_scale_mode: SliceScaleMode::Stretch,
                max_corner_scale: scale
            }),
        }
    }
}

/// BSN Tileable image
/// img - name of image, from which tile are to be made
/// scale - scale of pixels of image
/// size - Vec2 of width and height of pixels that image will use on screen
pub fn recursive_image(scale: f32, size: Vec2, img: Handle<Image>) -> impl Scene {
    bsn! {
        Sprite {
            image: img,
            // custom_size: {Some(Vec2::new(final_size, 16.))}
            custom_size: {Some(size)}
            image_mode: SpriteImageMode::Tiled {
                tile_x: true,
                tile_y: true,
                stretch_value: scale,
            },
        }
    }
}


pub fn nine_slice_button(img_px: f32, scale: f32, img: Handle<Image>, b: Handle<TextureAtlasLayout>, atl_id: usize) -> impl Scene {
    bsn! {
        Button
        Hovered(false)
        @nine_slice_panel(img_px, scale, img)
        ImageNode {
            texture_atlas: {
                TextureAtlasTemplate {
                    layout: b.into(),
                    index: atl_id,
                }
            }
        }
    }
}

#[derive(Component, Clone, Default)]
pub struct LockedButton;

