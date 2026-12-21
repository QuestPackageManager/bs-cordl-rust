use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HelpFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "HelpFlowCoordinator", feature = "HelpFlowCoordinator")]
    class HelpFlowCoordinator: crate::HMUI::FlowCoordinator {
        fields {
            pub _helpMenuViewController: __il::Gc<crate::GlobalNamespace::HelpMenuViewController>,
            pub _menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _howToPlayViewController: __il::Gc<crate::GlobalNamespace::HowToPlayViewController>,
            pub _helpNavigationController: __il::Gc<crate::GlobalNamespace::HelpNavigationController>,
            pub _playerStatisticsViewController: __il::Gc<crate::GlobalNamespace::PlayerStatisticsViewController>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::HelpFlowCoordinator>>>,
        }
        consts {
            kEulaMenu: &'static str = "EULA_MENU";
            kHealthWarningMenu: &'static str = "HEALTH_AND_SAFETY_MENU";
            kHowToPlayMenu: &'static str = "LABEL_HOW_TO_PLAY";
            kLicensesMenu: &'static str = "SOFTWARE_LICENSES";
            kPrivacyPolicyMenu: &'static str = "PRIVACY_POLICY_MENU";
        }
        methods {
            virtual(10) fn BackButtonWasPressed(topViewController: __il::Gc<crate::HMUI::ViewController>);
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(5) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleDidSelectHelpSubMenu(viewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn HandleHowToPlayViewControllerDidFinish(howToPlayOptions: crate::GlobalNamespace::HowToPlayViewController_HowToPlayOptions);
            ctor fn New();
            inst fn ReplaceViewController(viewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::HelpFlowCoordinator>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::HelpFlowCoordinator>>>);
        }
    }
}
