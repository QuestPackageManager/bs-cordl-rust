use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SoloFreePlayFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "SoloFreePlayFlowCoordinator", feature = "SoloFreePlayFlowCoordinator")]
    class SoloFreePlayFlowCoordinator: crate::GlobalNamespace::SinglePlayerLevelSelectionFlowCoordinator {
        fields {
            pub _defaultLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _resultsClearedLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _resultsFailedLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _menuLightsManager: __il::Gc<crate::GlobalNamespace::MenuLightsManager>,
            pub _resultsViewController: __il::Gc<crate::GlobalNamespace::ResultsViewController>,
            pub _platformLeaderboardViewController: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardViewController>,
            pub _platformLeaderboardsModel: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel>,
            pub _beatLeaderboards: __il::Gc<crate::BeatSaber::Main::Leaderboards::BeatLeaderboards>,
        }
        methods {
            inst fn HandleResultsViewControllerContinueButtonPressed(viewController: __il::Gc<crate::GlobalNamespace::ResultsViewController>);
            inst fn HandleResultsViewControllerRestartButtonPressed(resultsViewController: __il::Gc<crate::GlobalNamespace::ResultsViewController>);
            virtual(39) fn HandleStandardLevelWasRestarted(so: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, results: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn IsNewHighScore(playerLevelStats: __il::Gc<crate::GlobalNamespace::PlayerLevelStatsData>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>) -> bool;
            ctor fn New();
            virtual(38) fn ProcessLevelCompletionResultsAfterLevelDidFinish(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, transformedBeatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, beatmapKey: crate::GlobalNamespace::BeatmapKey, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, practice: bool);
            virtual(32) fn Refresh();
            virtual(36) fn SinglePlayerLevelSelectionFlowCoordinatorDidActivate(firstActivation: bool, addedToHierarchy: bool);
            virtual(37) fn SinglePlayerLevelSelectionFlowCoordinatorDidDeactivate(removedFromHierarchy: bool);
            inst fn __SetupFromDestination(runLevelMenuDestination: __il::Gc<crate::GlobalNamespace::RunLevelMenuDestination>);
            inst fn _ctor() = ".ctor";
            virtual(33) fn get_gameMode() -> __il::Gc<__il::Il2CppString>;
            virtual(35) fn get_leaderboardViewController() -> __il::Gc<crate::GlobalNamespace::LeaderboardViewController>;
            virtual(18) fn get_mainTitle() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_showBackButtonForMainViewController() -> bool;
        }
    }
}
