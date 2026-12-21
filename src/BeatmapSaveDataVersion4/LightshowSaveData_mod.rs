use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+LightshowSaveData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "LightshowSaveData", feature = "BeatmapSaveDataVersion4+LightshowSaveData")]
    class LightshowSaveData: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<__il::Il2CppString>,
            pub waypoints: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::BeatmapBeatIndex>>>,
            pub waypointsData: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Waypoint>>,
            pub basicEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::BeatIndex>>>,
            pub basicEventsData: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::BasicEvent>>,
            pub colorBoostEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::BeatIndex>>>,
            pub colorBoostEventsData: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorBoostEvent>>,
            pub eventBoxGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::EventBoxGroup>>>,
            pub indexFilters: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::IndexFilter>>,
            pub lightColorEventBoxes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::LightColorEventBox>>,
            pub lightColorEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::LightColorEvent>>,
            pub lightRotationEventBoxes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::LightRotationEventBox>>,
            pub lightRotationEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::LightRotationEvent>>,
            pub lightTranslationEventBoxes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::LightTranslationEventBox>>,
            pub lightTranslationEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::LightTranslationEvent>>,
            pub fxEventBoxes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::FxEventBox>>,
            pub floatFxEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::FloatFxEvent>>,
            pub basicEventTypesWithKeywords: __il::Gc<crate::BeatmapSaveDataCommon::BasicEventTypesWithKeywords>,
            pub useNormalEventsAsCompatibleEvents: bool,
        }
        consts {
            kCurrentVersion: &'static str = "4.0.0";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
