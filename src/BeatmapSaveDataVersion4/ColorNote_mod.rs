use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+ColorNote")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "ColorNote", feature = "BeatmapSaveDataVersion4+ColorNote")]
    struct ColorNote {
        fields {
            pub x: i32,
            pub y: i32,
            pub a: i32,
            pub c: crate::BeatmapSaveDataCommon::NoteColorType,
            pub d: crate::BeatmapSaveDataCommon::NoteCutDirection,
        }
    }
}
