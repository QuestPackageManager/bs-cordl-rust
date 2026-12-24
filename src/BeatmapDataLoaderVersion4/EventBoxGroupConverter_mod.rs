use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+EventBoxGroupConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "EventBoxGroupConverter", feature = "BeatmapDataLoaderVersion4+EventBoxGroupConverter")]
    class EventBoxGroupConverter: __il::Il2CppObject, contract = EventBoxGroupConverter_Methods {
        fields {
            pub lightshowSaveData: __il::Gc<crate::BeatmapSaveDataVersion4::LightshowSaveData>,
            pub _lightGroups: __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>,
            pub _boxConverter: __il::Gc<crate::GlobalNamespace::IBeatmapBoxConverter>,
        }
        methods {
            inst fn Convert(eventBoxGroup: __il::Gc<crate::BeatmapSaveDataVersion4::EventBoxGroup>, channel: i32) -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>;
            abstract(5) fn ConvertEvents(eventBox: crate::BeatmapSaveDataVersion4::EventBox, indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>;
            abstract(4) fn GetGroupSize(lightGroup: __il::Gc<crate::GlobalNamespace::ILightGroup>, eventBox: crate::BeatmapSaveDataVersion4::EventBox) -> i32;
            ctor fn New(lightshowSaveData: __il::Gc<crate::BeatmapSaveDataVersion4::LightshowSaveData>, lightGroups: __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>, boxConverter: __il::Gc<crate::GlobalNamespace::IBeatmapBoxConverter>);
            inst fn _ctor(lightshowSaveData: __il::Gc<crate::BeatmapSaveDataVersion4::LightshowSaveData>, lightGroups: __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>, boxConverter: __il::Gc<crate::GlobalNamespace::IBeatmapBoxConverter>) = ".ctor";
        }
    }
}
