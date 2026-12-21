use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "StandardLevelScenesTransitionSetupDataSO", feature = "StandardLevelScenesTransitionSetupDataSO")]
    class StandardLevelScenesTransitionSetupDataSO: crate::GlobalNamespace::LevelScenesTransitionSetupDataSO {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>,
            pub _gameMode_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _beatmapKey_k__BackingField: crate::GlobalNamespace::BeatmapKey,
            pub _beatmapLevel_k__BackingField: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _practiceSettings_k__BackingField: __il::Gc<crate::GlobalNamespace::PracticeSettings>,
            pub _usingOverrideColorScheme_k__BackingField: bool,
            pub _colorScheme_k__BackingField: __il::Gc<crate::GlobalNamespace::ColorScheme>,
            pub _usingOverrideEnvironment_k__BackingField: bool,
            pub _targetEnvironmentInfo_k__BackingField: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>,
            pub _originalEnvironmentInfo_k__BackingField: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>,
            pub _gameplayModifiers_k__BackingField: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
        }
        methods {
            inst fn Finish(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            static fn GetColorInfo(playerOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, playerOverrideLightshowColors: bool, beatmapOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, targetEnvironmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, usingOverrideEnvironment: bool) -> crate::System::ValueTuple_2<bool, __il::Gc<crate::GlobalNamespace::ColorScheme>>;
            static fn GetEnvironmentInfo(beatmapKey: crate::GlobalNamespace::BeatmapKey, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>) -> crate::System::ValueTuple_3<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, bool>;
            static fn GetEnvironmentOverride(targetEnvironmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>) -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            inst fn Init(gameMode: __il::Gc<__il::Il2CppString>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>, playerOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, playerOverrideLightshowColors: bool, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, gameplayAdditionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>, beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>, beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, recordingToolData: crate::System::Nullable_1<crate::GlobalNamespace::RecordingToolManager_SetupData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>);
            inst fn get_beatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn get_beatmapLevel() -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            inst fn get_colorScheme() -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            inst fn get_gameMode() -> __il::Gc<__il::Il2CppString>;
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            inst fn get_originalEnvironmentInfo() -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            inst fn get_practiceSettings() -> __il::Gc<crate::GlobalNamespace::PracticeSettings>;
            inst fn get_targetEnvironmentInfo() -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            inst fn get_usingOverrideColorScheme() -> bool;
            inst fn get_usingOverrideEnvironment() -> bool;
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>);
            inst fn set_beatmapKey(value: crate::GlobalNamespace::BeatmapKey);
            inst fn set_beatmapLevel(value: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn set_colorScheme(value: __il::Gc<crate::GlobalNamespace::ColorScheme>);
            inst fn set_gameMode(value: __il::Gc<__il::Il2CppString>);
            inst fn set_gameplayModifiers(value: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn set_originalEnvironmentInfo(value: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>);
            inst fn set_practiceSettings(value: __il::Gc<crate::GlobalNamespace::PracticeSettings>);
            inst fn set_targetEnvironmentInfo(value: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>);
            inst fn set_usingOverrideColorScheme(value: bool);
            inst fn set_usingOverrideEnvironment(value: bool);
        }
    }
}
