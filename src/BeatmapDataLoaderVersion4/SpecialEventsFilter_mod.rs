use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+SpecialEventsFilter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "SpecialEventsFilter", feature = "BeatmapDataLoaderVersion4+SpecialEventsFilter")]
    class SpecialEventsFilter: __il::Il2CppObject {
        fields {
            pub _eventTypesToFilter: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>,
        }
        methods {
            inst fn IsEventValid(basicBeatmapEventType: crate::BeatmapSaveDataCommon::BeatmapEventType) -> bool;
            ctor fn New(basicEventTypesWithKeywords: __il::Gc<crate::BeatmapSaveDataCommon::BasicEventTypesWithKeywords>, environmentKeywords: __il::Gc<crate::GlobalNamespace::EnvironmentKeywords>);
            inst fn _ctor(basicEventTypesWithKeywords: __il::Gc<crate::BeatmapSaveDataCommon::BasicEventTypesWithKeywords>, environmentKeywords: __il::Gc<crate::GlobalNamespace::EnvironmentKeywords>) = ".ctor";
        }
    }
}
