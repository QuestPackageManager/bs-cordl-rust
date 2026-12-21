use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionDataSO")]
cordl_type! {
    #[il2cpp("", "MissionDataSO", feature = "MissionDataSO")]
    class MissionDataSO: crate::GlobalNamespace::PersistentScriptableObject {
        fields {
            pub _levelId: __il::Gc<__il::Il2CppString>,
            pub _songName: __il::Gc<__il::Il2CppString>,
            pub _beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub _beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub _missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _missionHelp: __il::Gc<crate::GlobalNamespace::MissionHelpSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beatmapCharacteristic() -> __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>;
            inst fn get_beatmapDifficulty() -> crate::GlobalNamespace::BeatmapDifficulty;
            inst fn get_beatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            inst fn get_missionHelp() -> __il::Gc<crate::GlobalNamespace::MissionHelpSO>;
            inst fn get_missionObjectives() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>;
            inst fn get_songName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
