use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PartyFreePlayFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "PartyFreePlayFlowCoordinator", feature = "PartyFreePlayFlowCoordinator")]
    class PartyFreePlayFlowCoordinator: crate::GlobalNamespace::SinglePlayerLevelSelectionFlowCoordinator {
        fields {
            pub _defaultLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _resultsClearedLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _resultsFailedLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _menuLightsManager: __il::Gc<crate::GlobalNamespace::MenuLightsManager>,
            pub _resultsViewController: __il::Gc<crate::GlobalNamespace::ResultsViewController>,
            pub _localLeaderboardViewController: __il::Gc<crate::GlobalNamespace::LocalLeaderboardViewController>,
            pub _enterNameViewController: __il::Gc<crate::GlobalNamespace::EnterPlayerGuestNameViewController>,
            pub _fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>,
        }
        methods {
            inst fn HandleResultsViewControllerContinueButtonPressed(resultsViewController: __il::Gc<crate::GlobalNamespace::ResultsViewController>);
            inst fn HandleResultsViewControllerRestartButtonPressed(resultsViewController: __il::Gc<crate::GlobalNamespace::ResultsViewController>);
            inst fn IsNewHighScore(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, leaderboardId: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            virtual(38) fn ProcessLevelCompletionResultsAfterLevelDidFinish(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, transformedBeatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, beatmapKey: crate::GlobalNamespace::BeatmapKey, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, practice: bool);
            inst fn ProcessScore(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, leaderboardId: __il::Gc<__il::Il2CppString>, playerName: __il::Gc<__il::Il2CppString>);
            virtual(36) fn SinglePlayerLevelSelectionFlowCoordinatorDidActivate(firstActivation: bool, addedToHierarchy: bool);
            virtual(37) fn SinglePlayerLevelSelectionFlowCoordinatorDidDeactivate(removedFromHierarchy: bool);
            inst fn WillScoreGoToLeaderboard(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, leaderboardId: __il::Gc<__il::Il2CppString>, practice: bool) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(33) fn get_gameMode() -> __il::Gc<__il::Il2CppString>;
            virtual(35) fn get_leaderboardViewController() -> __il::Gc<crate::GlobalNamespace::LeaderboardViewController>;
            virtual(18) fn get_mainTitle() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_showBackButtonForMainViewController() -> bool;
        }
    }
}
