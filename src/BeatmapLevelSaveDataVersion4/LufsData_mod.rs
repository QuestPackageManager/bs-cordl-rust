use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelSaveDataVersion4+LufsData")]
cordl_type! {
    #[il2cpp("BeatmapLevelSaveDataVersion4", "LufsData", feature = "BeatmapLevelSaveDataVersion4+LufsData")]
    struct LufsData {
        fields {
            pub si: i32,
            pub ei: i32,
            pub l: f32,
        }
    }
}
