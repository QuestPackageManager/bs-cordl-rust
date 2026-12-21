use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+LightRotationEventBoxGroupConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "LightRotationEventBoxGroupConverter", feature = "BeatmapDataLoaderVersion4+LightRotationEventBoxGroupConverter")]
    class LightRotationEventBoxGroupConverter: crate::BeatmapDataLoaderVersion4::EventBoxGroupConverter {
        methods {
            virtual(5) fn ConvertEvents(eventBox: crate::BeatmapSaveDataVersion4::EventBox, indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>;
            virtual(4) fn GetGroupSize(lightGroup: __il::Gc<crate::GlobalNamespace::ILightGroup>, eventBox: crate::BeatmapSaveDataVersion4::EventBox) -> i32;
            ctor fn New(lightshowSaveData: __il::Gc<crate::BeatmapSaveDataVersion4::LightshowSaveData>, lightGroups: __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>, boxConverter: __il::Gc<crate::GlobalNamespace::IBeatmapBoxConverter>);
            inst fn _ctor(lightshowSaveData: __il::Gc<crate::BeatmapSaveDataVersion4::LightshowSaveData>, lightGroups: __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>, boxConverter: __il::Gc<crate::GlobalNamespace::IBeatmapBoxConverter>) = ".ctor";
        }
    }
}
