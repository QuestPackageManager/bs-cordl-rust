use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+ColorBoostEventItemConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "ColorBoostEventItemConverter", feature = "BeatmapDataLoaderVersion4+ColorBoostEventItemConverter")]
    class ColorBoostEventItemConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _colorBoostEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorBoostEvent>>,
        }
        methods {
            inst fn Convert(index: __il::Gc<crate::BeatmapSaveDataVersion4::BeatIndex>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            ctor fn New(colorBoostEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorBoostEvent>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>);
            inst fn _ctor(colorBoostEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorBoostEvent>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>) = ".ctor";
        }
    }
}
