use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CampaignFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "CampaignFlowCoordinator", feature = "CampaignFlowCoordinator")]
    class CampaignFlowCoordinator: crate::HMUI::FlowCoordinator, marker = UnityObject {
        fields {
            pub _defaultLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _resultsClearedLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _resultsFailedLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _newObjectiveLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _menuLightsManager: __il::Gc<crate::GlobalNamespace::MenuLightsManager>,
            pub _missionSelectionNavigationController: __il::Gc<crate::GlobalNamespace::MissionSelectionNavigationController>,
            pub _missionResultsViewController: __il::Gc<crate::GlobalNamespace::MissionResultsViewController>,
            pub _gameplaySetupViewController: __il::Gc<crate::GlobalNamespace::GameplaySetupViewController>,
            pub _missionHelpViewController: __il::Gc<crate::GlobalNamespace::MissionHelpViewController>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _campaignProgressModel: __il::Gc<crate::GlobalNamespace::CampaignProgressModel>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::CampaignFlowCoordinator>>>,
            pub _showCredits: bool,
        }
        methods {
            virtual(10) fn BackButtonWasPressed(topViewController: __il::Gc<crate::HMUI::ViewController>);
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(5) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleMissionHelpViewControllerDidFinish(viewController: __il::Gc<crate::GlobalNamespace::MissionHelpViewController>);
            inst fn HandleMissionLevelSceneDidFinish(missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>, missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            inst fn HandleMissionLevelSceneRestarted(missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>, missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            inst fn HandleMissionResultsViewControllerContinueButtonPressed(viewController: __il::Gc<crate::GlobalNamespace::MissionResultsViewController>);
            inst fn HandleMissionResultsViewControllerRetryButtonPressed(viewController: __il::Gc<crate::GlobalNamespace::MissionResultsViewController>);
            inst fn HandleMissionSelectionNavigationControllerDidPressPlayButton(viewController: __il::Gc<crate::GlobalNamespace::MissionSelectionNavigationController>);
            ctor fn New();
            inst fn StartLevel(beforeSceneSwitchCallback: __il::Gc<crate::System::Action>);
            virtual(8) fn TopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn UpdatePlayerStatistics(missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>, missionNode: __il::Gc<crate::GlobalNamespace::MissionNode>);
            inst fn _HandleMissionResultsViewControllerContinueButtonPressed_b__23_0() = "<HandleMissionResultsViewControllerContinueButtonPressed>b__23_0";
            inst fn _HandleMissionResultsViewControllerContinueButtonPressed_b__23_1(presented: bool) = "<HandleMissionResultsViewControllerContinueButtonPressed>b__23_1";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::CampaignFlowCoordinator>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::CampaignFlowCoordinator>>>);
        }
    }
}
