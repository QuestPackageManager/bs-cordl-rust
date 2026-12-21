use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionLevelScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "MissionLevelScenesTransitionSetupDataSO", feature = "MissionLevelScenesTransitionSetupDataSO")]
    class MissionLevelScenesTransitionSetupDataSO: crate::GlobalNamespace::LevelScenesTransitionSetupDataSO {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>,
            pub _missionId_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Finish(levelCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            inst fn Init(missionId: __il::Gc<__il::Il2CppString>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>, playerOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, playerOverrideLightshowColors: bool, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>, backButtonText: __il::Gc<__il::Il2CppString>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>);
            inst fn get_missionId() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>);
            inst fn set_missionId(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
