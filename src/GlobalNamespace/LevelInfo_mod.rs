use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelInfo")]
cordl_type! {
    #[il2cpp("", "LevelInfo", feature = "LevelInfo")]
    class LevelInfo: __il::Il2CppObject {
        fields {
            pub _levelID_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _beatmaps_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapInfo>>>,
            pub _songDurationMs_k__BackingField: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beatmaps() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapInfo>>>;
            inst fn get_levelID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_songDurationMs() -> i32;
            inst fn set_beatmaps(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapInfo>>>);
            inst fn set_levelID(value: __il::Gc<__il::Il2CppString>);
            inst fn set_songDurationMs(value: i32);
        }
    }
}
