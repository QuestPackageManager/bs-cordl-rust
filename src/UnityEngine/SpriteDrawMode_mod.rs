use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SpriteDrawMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "SpriteDrawMode")]
    enum SpriteDrawMode: i32 {
        Simple = 0i32,
        Sliced = 1i32,
        Tiled = 2i32,
    }
}
