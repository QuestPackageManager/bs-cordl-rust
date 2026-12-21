use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayCoreSceneSetupData")]
cordl_type! {
    #[il2cpp("", "GameplayCoreSceneSetupData", feature = "GameplayCoreSceneSetupData")]
    class GameplayCoreSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub beatmapBasicData: __il::Gc<crate::GlobalNamespace::BeatmapBasicData>,
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
            pub practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>,
            pub targetEnvironmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>,
            pub originalEnvironmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>,
            pub colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>,
            pub recordingToolData: crate::System::Nullable_1<crate::GlobalNamespace::RecordingToolManager_SetupData>,
            pub environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _songAudioClip_k__BackingField: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _beatmapLevelData_k__BackingField: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>,
            pub _transformedBeatmapData_k__BackingField: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub _beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>,
            pub _allowNullBeatmapLevelData: bool,
            pub _enableBeatmapDataCaching: bool,
        }
        methods {
            inst fn ApplyDisableUpdateAlwaysConfiguration();
            inst fn LoadTransformedBeatmapData();
            inst fn LoadTransformedBeatmapDataAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, targetEnvironmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, originalEnvironmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>, beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>, enableBeatmapDataCaching: bool, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, allowNullBeatmapLevelData: bool, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, recordingToolData: crate::System::Nullable_1<crate::GlobalNamespace::RecordingToolManager_SetupData>);
            inst fn TransformBeatmapData(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>) -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
            inst fn _ctor(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, targetEnvironmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, originalEnvironmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>, beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>, enableBeatmapDataCaching: bool, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, allowNullBeatmapLevelData: bool, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, recordingToolData: crate::System::Nullable_1<crate::GlobalNamespace::RecordingToolManager_SetupData>) = ".ctor";
            inst fn get_beatmapLevelData() -> __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>;
            inst fn get_songAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
            inst fn get_transformedBeatmapData() -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
            inst fn set_beatmapLevelData(value: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>);
            inst fn set_songAudioClip(value: __il::Gc<crate::UnityEngine::AudioClip>);
            inst fn set_transformedBeatmapData(value: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>);
        }
    }
}
