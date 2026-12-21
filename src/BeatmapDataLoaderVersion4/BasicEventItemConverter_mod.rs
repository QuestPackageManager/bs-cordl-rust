use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+BasicEventItemConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "BasicEventItemConverter", feature = "BeatmapDataLoaderVersion4+BasicEventItemConverter")]
    class BasicEventItemConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _basicEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::BasicEvent>>,
            pub _specialEventsFilter: __il::Gc<crate::BeatmapDataLoaderVersion4::SpecialEventsFilter>,
            pub _lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>,
        }
        methods {
            inst fn Convert(index: __il::Gc<crate::BeatmapSaveDataVersion4::BeatIndex>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            ctor fn New(basicEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::BasicEvent>>, specialEventsFilter: __il::Gc<crate::BeatmapDataLoaderVersion4::SpecialEventsFilter>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>);
            inst fn _ctor(basicEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::BasicEvent>>, specialEventsFilter: __il::Gc<crate::BeatmapDataLoaderVersion4::SpecialEventsFilter>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) = ".ctor";
        }
    }
}
