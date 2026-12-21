use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+BasicEvent")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "BasicEvent", feature = "BeatmapSaveDataVersion4+BasicEvent")]
    struct BasicEvent {
        fields {
            pub t: crate::BeatmapSaveDataCommon::BeatmapEventType,
            pub i: i32,
            pub f: f32,
        }
    }
}
