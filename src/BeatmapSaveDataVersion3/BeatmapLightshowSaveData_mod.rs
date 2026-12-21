use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+BeatmapLightshowSaveData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "BeatmapLightshowSaveData", feature = "BeatmapSaveDataVersion3+BeatmapLightshowSaveData")]
    class BeatmapLightshowSaveData: __il::Il2CppObject {
        fields {
            pub basicBeatmapEvents: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::BasicEventData>>>,
            pub colorBoostBeatmapEvents: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::ColorBoostEventData>>>,
            pub lightColorEventBoxGroups: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightColorEventBoxGroup>>>,
            pub lightRotationEventBoxGroups: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightRotationEventBoxGroup>>>,
            pub lightTranslationEventBoxGroups: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationEventBoxGroup>>>,
            pub vfxEventBoxGroups: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::FxEventBoxGroup>>>,
            pub _fxEventsCollection: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventsCollection>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isEmpty() -> bool;
        }
    }
}
