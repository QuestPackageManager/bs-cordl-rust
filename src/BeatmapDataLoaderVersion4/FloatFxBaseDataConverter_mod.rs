use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+FloatFxBaseDataConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "FloatFxBaseDataConverter", feature = "BeatmapDataLoaderVersion4+FloatFxBaseDataConverter")]
    class FloatFxBaseDataConverter: __il::Il2CppObject {
        methods {
            static fn Convert(beat: f32, floatFxEvent: crate::BeatmapSaveDataVersion4::FloatFxEvent) -> __il::Gc<crate::GlobalNamespace::FloatFxBaseData>;
        }
    }
}
