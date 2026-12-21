use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+LightTranslationBaseDataConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "LightTranslationBaseDataConverter", feature = "BeatmapDataLoaderVersion4+LightTranslationBaseDataConverter")]
    class LightTranslationBaseDataConverter: __il::Il2CppObject {
        methods {
            static fn Convert(beat: f32, lightTranslationEvent: crate::BeatmapSaveDataVersion4::LightTranslationEvent) -> __il::Gc<crate::GlobalNamespace::LightTranslationBaseData>;
        }
    }
}
