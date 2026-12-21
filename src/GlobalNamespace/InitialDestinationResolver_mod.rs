use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InitialDestinationResolver")]
cordl_type! {
    #[il2cpp("", "InitialDestinationResolver", feature = "InitialDestinationResolver")]
    class InitialDestinationResolver: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Destinations::IInitialDestinationResolver,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _controller: __il::Gc<crate::BeatSaber::Destinations::InitialDestinationController>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>,
            pub _playerDataFileModel: __il::Gc<crate::GlobalNamespace::PlayerDataFileModel>,
            pub _beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>,
            pub _colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _missionObjectiveTypeCollection: __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeCollection>,
            pub _terminalRunner: __il::Gc<crate::GlobalNamespace::TerminalController>,
            pub _appInitSceneSetupData: __il::Gc<crate::GlobalNamespace::AppInitScenesTransitionSetupData_AppInitSceneSetupData>,
            pub _appInitScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::AppInitScenesTransitionSetupData>,
            pub _standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>,
            pub _multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>,
            pub _missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>,
            pub _tutorialScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>,
            pub _creditsScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupData>,
            pub _healthWarningScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::HealthWarningScenesTransitionSetupData>,
            pub _shaderWarmupSceneSetupData: __il::Gc<crate::GlobalNamespace::ShaderWarmupScenesTransitionSetupData>,
            pub _menuScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MenuScenesTransitionSetupData>,
            pub _startupErrorScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StartupErrorScenesTransitionSetupData>,
            pub _lastDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>,
        }
        methods {
            inst fn ClearPreviousState();
            static fn DelaySmallAmountOfTime() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn GameModeForLevelStart(levelStartSource: crate::BeatSaber::Destinations::LevelStartSource) -> crate::GlobalNamespace::GameMode;
            inst fn GetTransitionLengthForCurrentFade() -> f32;
            inst fn GoToCreditsAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>, shouldReplace: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToMainMenuAsync(shouldReplace: bool, shouldReclaimMemory: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToMissionLevelAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>, shouldReplace: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToMultiplayerLevelAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>, shouldReplace: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToStandardLevelAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>, shouldReplace: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToStartupErrorAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToTargetDestinationAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>, shouldReplace: bool, shouldReclaimMemory: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToTutorialAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>, shouldReplace: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn HandleCreditsSceneDidFinish(setupData: __il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupData>);
            inst fn HandleMissionSceneDidFinish(setupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>, missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            inst fn HandleStandardLevelSetupDataFinishEvent(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn HandleTutorialSceneDidFinish(setupData: __il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>, tutorialEndStateType: crate::GlobalNamespace::TutorialScenesTransitionSetupData_TutorialEndStateType);
            inst fn Initialize();
            inst fn InitializeScenesAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InitializeStandardLevelSetupData(setupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>);
            ctor fn New();
            inst fn PrepareParametersForLevelSetupData(parameters: __il::Gc<crate::BeatSaber::Destinations::LevelStartDestinationParameters>, beatmapLevelKey: __il::ByRefMut<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>, playerSpecificSettings: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>>, overrideEnvironmentSettings: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>>, playerOverrideColorScheme: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::ColorScheme>>, environmentOverride: __il::ByRefMut<__il::Gc<crate::BeatSaber::Destinations::GameplayEnvironmentOverride>>);
            inst fn PresentHealthWarningAsync(shouldPreloadMainMenu: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn PresentShaderWarmUpAsync(minDurationSeconds: f32, shouldReclaimMemory: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ShouldGoDirectlyToMenu() -> bool;
            inst fn _GoToMissionLevelAsync_b__31_0(objective: __il::Gc<crate::BeatSaber::Destinations::SimpleMissionObjective>) -> __il::Gc<crate::GlobalNamespace::MissionObjective> = "<GoToMissionLevelAsync>b__31_0";
            static fn _GoToMultiplayerLevelAsync_g__InitializeMultiplayerMocks_38_0(container: __il::Gc<crate::Zenject::DiContainer>) = "<GoToMultiplayerLevelAsync>g__InitializeMultiplayerMocks|38_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
