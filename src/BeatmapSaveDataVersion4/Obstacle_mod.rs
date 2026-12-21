use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+Obstacle")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "Obstacle", feature = "BeatmapSaveDataVersion4+Obstacle")]
    struct Obstacle {
        fields {
            pub x: i32,
            pub y: i32,
            pub d: f32,
            pub w: i32,
            pub h: i32,
        }
    }
}
