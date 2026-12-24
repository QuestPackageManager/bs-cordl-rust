use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SinglePlayerLevelSelectionFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "SinglePlayerLevelSelectionFlowCoordinator", feature = "SinglePlayerLevelSelectionFlowCoordinator")]
    class SinglePlayerLevelSelectionFlowCoordinator: crate::GlobalNamespace::LevelSelectionFlowCoordinator, contract = SinglePlayerLevelSelectionFlowCoordinator_Methods, marker = UnityObject {
        fields {
            pub _practiceViewController: __il::Gc<crate::GlobalNamespace::PracticeViewController>,
            pub _gameplaySetupViewController: __il::Gc<crate::GlobalNamespace::GameplaySetupViewController>,
            pub _menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _appStaticSettings: __il::Gc<crate::GlobalNamespace::AppStaticSettingsSO>,
            pub _customLevelsSettings: __il::Gc<crate::GlobalNamespace::CustomLevelsSettings>,
            pub _safeAreaFocusedSimpleDialogPromptViewController: __il::Gc<crate::GlobalNamespace::SafeAreaFocusedSimpleDialogPromptViewController>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SinglePlayerLevelSelectionFlowCoordinator>>>,
        }
        consts {
            kTitlePracticeModeLocalizationKey: &'static str = "TITLE_PRACTICE_MODE";
        }
        methods {
            virtual(26) fn ActionButtonWasPressed();
            virtual(10) fn BackButtonWasPressed(topViewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn DismissPracticeViewController(finishedCallback: __il::Gc<crate::System::Action>, immediately: bool);
            inst fn HandleBasicLevelCompletionResults(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, practice: bool) -> bool;
            inst fn HandlePracticeViewControllerDidPressPlayButton();
            inst fn HandleStandardLevelDidFinish(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            virtual(39) fn HandleStandardLevelWasRestarted(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, results: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn LevelSelectionFlowCoordinatorDidActivate(firstActivation: bool, addedToHierarchy: bool);
            inst fn LevelSelectionFlowCoordinatorDidDeactivate(removedFromHierarchy: bool);
            virtual(25) fn LevelSelectionFlowCoordinatorTopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            ctor fn New();
            virtual(27) fn PracticeButtonWasPressed();
            virtual(38) fn ProcessLevelCompletionResultsAfterLevelDidFinish(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, transformedBeatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, beatmapKey: crate::GlobalNamespace::BeatmapKey, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, practice: bool);
            virtual(28) fn SelectionDidChange(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            inst fn SetupGameplaySetupViewController(showModifiers: bool, showEnvironmentOverrideSettings: bool, showColorSchemesSettings: bool);
            virtual(36) fn SinglePlayerLevelSelectionFlowCoordinatorDidActivate(firstActivation: bool, addedToHierarchy: bool);
            virtual(37) fn SinglePlayerLevelSelectionFlowCoordinatorDidDeactivate(removedFromHierarchy: bool);
            inst fn StartLevel(beforeSceneSwitchCallback: __il::Gc<crate::System::Action>, practice: bool);
            inst fn StartLevelOrShow360Prompt(beforeSceneSwitchCallback: __il::Gc<crate::System::Action>, practice: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SinglePlayerLevelSelectionFlowCoordinator>>>);
            virtual(19) fn get_enableCustomLevels() -> bool;
            abstract(33) fn get_gameMode() -> crate::GlobalNamespace::GameMode;
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            virtual(34) fn get_hideGameplaySetup() -> bool;
            virtual(12) fn get_initialLeftScreenViewController() -> __il::Gc<crate::HMUI::ViewController>;
            virtual(11) fn get_initialTopScreenViewController() -> __il::Gc<crate::HMUI::ViewController>;
            inst fn get_isInPracticeView() -> bool;
            virtual(35) fn get_leaderboardViewController() -> __il::Gc<crate::GlobalNamespace::LeaderboardViewController>;
            inst fn get_playerSettings() -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>;
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SinglePlayerLevelSelectionFlowCoordinator>>>);
        }
    }
}
