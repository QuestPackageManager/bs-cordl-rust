use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+SpawnRotation")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "SpawnRotation", feature = "BeatmapSaveDataVersion4+SpawnRotation")]
    struct SpawnRotation {
        fields {
            pub t: crate::BeatmapSaveDataCommon::ExecutionTime,
            pub r: f32,
        }
    }
}
