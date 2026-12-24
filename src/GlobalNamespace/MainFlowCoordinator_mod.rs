use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "MainFlowCoordinator", feature = "MainFlowCoordinator")]
    class MainFlowCoordinator: crate::HMUI::FlowCoordinator, marker = UnityObject {
        fields {
            pub _defaultLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _soloFreePlayFlowCoordinator: __il::Gc<crate::GlobalNamespace::SoloFreePlayFlowCoordinator>,
            pub _partyFreePlayFlowCoordinator: __il::Gc<crate::GlobalNamespace::PartyFreePlayFlowCoordinator>,
            pub _campaignFlowCoordinator: __il::Gc<crate::GlobalNamespace::CampaignFlowCoordinator>,
            pub _settingsFlowCoordinator: __il::Gc<crate::GlobalNamespace::SettingsFlowCoordinator>,
            pub _multiplayerModeSelectionFlowCoordinator: __il::Gc<crate::GlobalNamespace::MultiplayerModeSelectionFlowCoordinator>,
            pub _helpFlowCoordinator: __il::Gc<crate::GlobalNamespace::HelpFlowCoordinator>,
            pub _editAvatarFlowCoordinatorHelper: __il::Gc<crate::GlobalNamespace::EditAvatarFlowCoordinatorHelper>,
            pub _simpleDialogPromptViewController: __il::Gc<crate::GlobalNamespace::SimpleDialogPromptViewController>,
            pub _mainMenuViewController: __il::Gc<crate::GlobalNamespace::MainMenuViewController>,
            pub _playerOptionsViewController: __il::Gc<crate::GlobalNamespace::PlayerOptionsViewController>,
            pub _optionsViewController: __il::Gc<crate::GlobalNamespace::OptionsViewController>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _menuLightsManager: __il::Gc<crate::GlobalNamespace::MenuLightsManager>,
            pub _fadeInOut: __il::Gc<crate::GlobalNamespace::FadeInOutController>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>,
            pub _additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>,
            pub _menuDestinationRequest: __il::Gc<crate::GlobalNamespace::MenuDestination>,
            pub _afterDialogPromptFlowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>,
            pub _goToMultiplayerAfterAvatarCreation: bool,
        }
        consts {
            kLabelOptionsLocalizationKey: &'static str = "LABEL_OPTIONS";
            kPromptHaventPlayedYetLocalizationKey: &'static str = "PROMPT_HAVENT_PLAYED_YET";
        }
        methods {
            virtual(10) fn BackButtonWasPressed(topViewController: __il::Gc<crate::HMUI::ViewController>);
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(5) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleCampaignFlowCoordinatorDidFinish(flowCoordinator: __il::Gc<crate::GlobalNamespace::CampaignFlowCoordinator>);
            inst fn HandleEditAvatarFlowCoordinatorHelperDidFinish(flowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>, finishAction: crate::GlobalNamespace::EditAvatarFlowCoordinatorHelper_FinishAction);
            inst fn HandleHelpFlowCoordinatorDidFinish(helpFlowCoordinator: __il::Gc<crate::GlobalNamespace::HelpFlowCoordinator>);
            inst fn HandleMainMenuViewControllerDidFinish(viewController: __il::Gc<crate::GlobalNamespace::MainMenuViewController>, subMenuType: crate::GlobalNamespace::MainMenuViewController_MenuButton);
            inst fn HandleMainMenuViewControllerPromoButtonWasPressed(promoInfo: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>);
            inst fn HandleMultiplayerDisclaimerDidFinishAction(buttonNumber: i32);
            inst fn HandleMultiplayerModeSelectionFlowCoordinatorDidFinish(multiplayerModeSelectionFlowCoordinator: __il::Gc<crate::GlobalNamespace::MultiplayerModeSelectionFlowCoordinator>);
            inst fn HandleOptionsViewControllerDidFinish(optionsType: crate::GlobalNamespace::OptionsViewController_OptionsButton);
            inst fn HandlePartyFreePlayFlowCoordinatorDidFinish(flowCoordinator: __il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator>);
            inst fn HandlePlayerOptionsViewControllerDidFinish(viewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn HandleSettingsFlowCoordinatorDidFinish(settingsFlowCoordinator: __il::Gc<crate::GlobalNamespace::SettingsFlowCoordinator>, finishAction: crate::GlobalNamespace::SettingsFlowCoordinator_FinishAction);
            inst fn HandleSoloFreePlayFlowCoordinatorDidFinish(flowCoordinator: __il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator>);
            virtual(9) fn InitialViewControllerWasPresented();
            ctor fn New();
            inst fn PresentFlowCoordinatorOrAskForTutorial(flowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>);
            inst fn PresentMultiplayerModeSelectionFlowCoordinatorWithDisclaimerAndAvatarCreator(presentImmediately: bool);
            inst fn ProcessMenuDestinationRequest(destination: __il::Gc<crate::GlobalNamespace::MenuDestination>);
            inst fn ProcessMenuDestinationRequestAfterFrameCoroutine(destination: __il::Gc<crate::GlobalNamespace::MenuDestination>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(8) fn TopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn _HandleMainMenuViewControllerDidFinish_b__31_0() = "<HandleMainMenuViewControllerDidFinish>b__31_0";
            inst fn _PresentFlowCoordinatorOrAskForTutorial_b__30_0(buttonNumber: i32) = "<PresentFlowCoordinatorOrAskForTutorial>b__30_0";
            inst fn _PresentFlowCoordinatorOrAskForTutorial_b__30_1() = "<PresentFlowCoordinatorOrAskForTutorial>b__30_1";
            inst fn _PresentMultiplayerModeSelectionFlowCoordinatorWithDisclaimerAndAvatarCreator_b__44_0(buttonNumber: i32) = "<PresentMultiplayerModeSelectionFlowCoordinatorWithDisclaimerAndAvatarCreator>b__44_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
