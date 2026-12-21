use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+Waypoint")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "Waypoint", feature = "BeatmapSaveDataVersion4+Waypoint")]
    struct Waypoint {
        fields {
            pub x: i32,
            pub y: i32,
            pub o: crate::BeatmapSaveDataCommon::OffsetDirection,
        }
    }
}
