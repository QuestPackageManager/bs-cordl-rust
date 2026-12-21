use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+LightColorBaseDataConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "LightColorBaseDataConverter", feature = "BeatmapDataLoaderVersion4+LightColorBaseDataConverter")]
    class LightColorBaseDataConverter: __il::Il2CppObject {
        methods {
            static fn Convert(beat: f32, lightColorEvent: crate::BeatmapSaveDataVersion4::LightColorEvent) -> __il::Gc<crate::GlobalNamespace::LightColorBaseData>;
        }
    }
}
