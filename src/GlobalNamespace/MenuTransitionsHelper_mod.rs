use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuTransitionsHelper")]
cordl_type! {
    #[il2cpp("", "MenuTransitionsHelper", feature = "MenuTransitionsHelper")]
    class MenuTransitionsHelper: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _appInitScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::AppInitScenesTransitionSetupData>,
            pub _standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>,
            pub _multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>,
            pub _missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>,
            pub _tutorialScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>,
            pub _creditsScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupData>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>,
            pub _beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _telemetryModel: __il::Gc<crate::Analytics::Model::TelemetryModel>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _gameplayEventsDispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>,
            pub _standardLevelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>,
            pub _standardLevelRestartedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>,
            pub _multiplayerLevelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>,
            pub _multiplayerDidDisconnectCallback: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>,
            pub _missionLevelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>,
            pub _missionLevelRestartedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleCreditsSceneDidFinish(creditsSceneTransitionSetupData: __il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupData>);
            inst fn HandleMainGameSceneDidFinish(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn HandleMissionLevelSceneDidFinish(missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>, missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            inst fn HandleMultiplayerLevelDidDisconnect(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleMultiplayerLevelDidFinish(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, multiplayerResultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>);
            inst fn HandleTutorialSceneDidFinish(tutorialSceneTransitionSetupData: __il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>, endState: crate::GlobalNamespace::TutorialScenesTransitionSetupData_TutorialEndStateType);
            inst fn IsStandardLevelSceneOnTop() -> bool;
            ctor fn New();
            inst fn RestartGame(finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            static fn SetProcessCulture(culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn ShowCredits();
            inst fn StartBeatmapEditor(beatmapEditorFinishedCallback: __il::Gc<crate::System::Action>);
            inst fn StartBeatmapEditorStandardLevel(beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, data: __il::ByRef<crate::GlobalNamespace::BeatmapEditorStartTestLevelData>, beforeSceneSwitchCallback: __il::Gc<crate::System::Action>, afterSceneSwitchCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, levelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::BeatmapEditor3D::BeatmapEditorStandardLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>);
            inst fn StartMissionLevel(missionId: __il::Gc<__il::Il2CppString>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, playerOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, playerOverrideLightshowColors: bool, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, beforeSceneSwitchCallback: __il::Gc<crate::System::Action>, levelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>, levelRestartedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MissionCompletionResults>>>);
            inst fn StartMultiplayerLevel(gameMode: crate::GlobalNamespace::GameMode, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, overrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, backButtonText: __il::Gc<__il::Il2CppString>, useTestNoteCutSoundEffects: bool, beforeSceneSwitchCallback: __il::Gc<crate::System::Action>, levelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>, didDisconnectCallback: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn StartStandardLevel(gameMode: crate::GlobalNamespace::GameMode, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>, playerOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, playerOverrideLightshowColors: bool, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, gameplayAdditionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>, beforeSceneSwitchToGameplayCallback: __il::Gc<crate::System::Action>, afterSceneSwitchToGameplayCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, levelFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>, levelRestartedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>);
            inst fn StartTutorial(playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, beforeSceneSwitchCallback: __il::Gc<crate::System::Action>);
            inst fn TryStopStandardLevel() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
