use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+LightColorEvent")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "LightColorEvent", feature = "BeatmapSaveDataVersion4+LightColorEvent")]
    struct LightColorEvent {
        fields {
            pub p: i32,
            pub e: crate::BeatmapSaveDataCommon::EaseType,
            pub c: crate::BeatmapSaveDataCommon::EnvironmentColorType,
            pub b: f32,
            pub f: i32,
            pub sb: f32,
            pub sf: i32,
        }
    }
}
