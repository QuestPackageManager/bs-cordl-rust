use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+LightTranslationEvent")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "LightTranslationEvent", feature = "BeatmapSaveDataVersion4+LightTranslationEvent")]
    struct LightTranslationEvent {
        fields {
            pub p: i32,
            pub e: crate::BeatmapSaveDataCommon::EaseType,
            pub t: f32,
        }
    }
}
