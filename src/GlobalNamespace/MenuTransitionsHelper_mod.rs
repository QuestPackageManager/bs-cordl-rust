use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuTransitionsHelper")]
cordl_type! {
    #[il2cpp("", "MenuTransitionsHelper", feature = "MenuTransitionsHelper")]
    class MenuTransitionsHelper: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _appInitScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO>,
            pub _standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>,
            pub _multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>,
            pub _missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>,
            pub _tutorialScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO>,
            pub _creditsScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupDataSO>,
            pub _healthWarningScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::HealthWarningScenesTransitionSetupDataSO>,
            pub _shaderWarmupSceneSetupData: __il::Gc<crate::GlobalNamespace::ShaderWarmupScenesTransitionSetupDataSO>,
            pub _menuScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MenuScenesTransitionSetupDataSO>,
            pub _startupErrorScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StartupErrorScenesTransitionSetupDataSO>,
            pub _recordingToolScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::RecordingToolScenesTransitionSetupDataSO>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>,
            pub _beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _telemetryModel: __il::Gc<crate::Analytics::Model::TelemetryModel>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _standardLevelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>,
            pub _standardLevelRestartedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>,
            pub _multiplayerLevelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>,
            pub _multiplayerDidDisconnectCallback: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>,
            pub _missionLevelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>,
            pub _missionLevelRestartedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>,
            pub _beatmapEditorFinishedCallback: __il::Gc<crate::System::Action>,
            pub _beatmapEditorGameplayLevelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::BeatmapEditor3D::BeatmapEditorStandardLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>,
        }
        methods {
            inst fn HandleCreditsSceneDidFinish(creditsSceneTransitionSetupData: __il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupDataSO>);
            inst fn HandleMainGameSceneDidFinish(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn HandleMissionLevelSceneDidFinish(missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            inst fn HandleMultiplayerLevelDidDisconnect(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleMultiplayerLevelDidFinish(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, multiplayerResultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>);
            inst fn HandleTutorialSceneDidFinish(tutorialSceneTransitionSetupData: __il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO>, endState: crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO_TutorialEndStateType);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RestartGame(finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn ShowCredits();
            inst fn StartBeatmapEditor(beatmapEditorFinishedCallback: __il::Gc<crate::System::Action>);
            inst fn StartBeatmapEditorStandardLevel(beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, data: __il::ByRef<crate::GlobalNamespace::BeatmapEditorStartTestLevelData>, beforeSceneSwitchCallback: __il::Gc<crate::System::Action>, afterSceneSwitchCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, levelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::BeatmapEditor3D::BeatmapEditorStandardLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>);
            inst fn StartMissionLevel(missionId: __il::Gc<__il::Il2CppString>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, playerOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, playerOverrideLightshowColors: bool, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, beforeSceneSwitchCallback: __il::Gc<crate::System::Action>, levelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>, levelRestartedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>);
            inst fn StartMultiplayerLevel(gameMode: __il::Gc<__il::Il2CppString>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, overrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, backButtonText: __il::Gc<__il::Il2CppString>, useTestNoteCutSoundEffects: bool, beforeSceneSwitchCallback: __il::Gc<crate::System::Action>, levelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>, didDisconnectCallback: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn StartStandardLevel(gameMode: __il::Gc<__il::Il2CppString>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>, playerOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, playerOverrideLightshowColors: bool, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, gameplayAdditionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>, beforeSceneSwitchToGameplayCallback: __il::Gc<crate::System::Action>, afterSceneSwitchToGameplayCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, levelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>, levelRestartedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, recordingToolData: crate::System::Nullable_1<crate::GlobalNamespace::RecordingToolManager_SetupData>);
            inst fn StartTutorial(playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, beforeSceneSwitchCallback: __il::Gc<crate::System::Action>);
            inst fn _ctor() = ".ctor";
            inst fn get_appInitScenesTransitionSetupData() -> __il::Gc<crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO>;
            inst fn get_creditsScenesTransitionSetupData() -> __il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupDataSO>;
            inst fn get_healthWarningScenesTransitionSetupData() -> __il::Gc<crate::GlobalNamespace::HealthWarningScenesTransitionSetupDataSO>;
            inst fn get_menuScenesTransitionSetupData() -> __il::Gc<crate::GlobalNamespace::MenuScenesTransitionSetupDataSO>;
            inst fn get_missionLevelScenesTransitionSetupData() -> __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>;
            inst fn get_multiplayerLevelScenesTransitionSetupData() -> __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>;
            inst fn get_recordingToolScenesTransitionSetupData() -> __il::Gc<crate::GlobalNamespace::RecordingToolScenesTransitionSetupDataSO>;
            inst fn get_shaderWarmupSceneSetupData() -> __il::Gc<crate::GlobalNamespace::ShaderWarmupScenesTransitionSetupDataSO>;
            inst fn get_standardLevelScenesTransitionSetupData() -> __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>;
            inst fn get_startupErrorScenesTransitionSetupData() -> __il::Gc<crate::GlobalNamespace::StartupErrorScenesTransitionSetupDataSO>;
            inst fn get_tutorialScenesTransitionSetupData() -> __il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO>;
        }
    }
}
