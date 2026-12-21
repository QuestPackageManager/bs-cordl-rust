use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+NoteJumpMovementSpeedEvent")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "NoteJumpMovementSpeedEvent", feature = "BeatmapSaveDataVersion4+NoteJumpMovementSpeedEvent")]
    struct NoteJumpMovementSpeedEvent {
        fields {
            pub d: f32,
            pub p: i32,
            pub e: crate::BeatmapSaveDataCommon::EaseType,
        }
    }
}
