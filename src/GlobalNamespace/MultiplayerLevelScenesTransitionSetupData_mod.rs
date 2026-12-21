use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLevelScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelScenesTransitionSetupData", feature = "MultiplayerLevelScenesTransitionSetupData")]
    class MultiplayerLevelScenesTransitionSetupData: crate::GlobalNamespace::LevelScenesTransitionSetupData {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>,
            pub didDisconnectEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, crate::GlobalNamespace::DisconnectedReason>>,
            pub _gameMode_k__BackingField: crate::GlobalNamespace::GameMode,
            pub _beatmapKey_k__BackingField: crate::GlobalNamespace::BeatmapKey,
            pub _beatmapLevel_k__BackingField: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _usingOverrideColorScheme_k__BackingField: bool,
            pub _colorScheme_k__BackingField: __il::Gc<crate::GlobalNamespace::ColorScheme>,
            pub _beatmapLevelData_k__BackingField: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>,
            pub _environmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>,
        }
        methods {
            inst fn Finish(resultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>);
            inst fn FinishWithDisconnect(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn Init(gameMode: crate::GlobalNamespace::GameMode, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, overrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>, gameplayAdditionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>);
            inst fn InitAndSetupScenes();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didDisconnectEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, crate::GlobalNamespace::DisconnectedReason>>);
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>);
            inst fn get_beatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn get_beatmapLevel() -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            inst fn get_beatmapLevelData() -> __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>;
            inst fn get_colorScheme() -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            inst fn get_gameMode() -> crate::GlobalNamespace::GameMode;
            inst fn get_gameModeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_usingOverrideColorScheme() -> bool;
            inst fn remove_didDisconnectEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, crate::GlobalNamespace::DisconnectedReason>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>);
            inst fn set_beatmapKey(value: crate::GlobalNamespace::BeatmapKey);
            inst fn set_beatmapLevel(value: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn set_beatmapLevelData(value: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>);
            inst fn set_colorScheme(value: __il::Gc<crate::GlobalNamespace::ColorScheme>);
            inst fn set_gameMode(value: crate::GlobalNamespace::GameMode);
            inst fn set_usingOverrideColorScheme(value: bool);
        }
    }
}
