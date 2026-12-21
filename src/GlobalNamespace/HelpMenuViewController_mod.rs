use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HelpMenuViewController")]
cordl_type! {
    #[il2cpp("", "HelpMenuViewController", feature = "HelpMenuViewController")]
    class HelpMenuViewController: crate::HMUI::ViewController {
        fields {
            pub _helpMenuSegmentedControl: __il::Gc<crate::HMUI::TextSegmentedControl>,
            pub _howToPlayViewController: __il::Gc<crate::GlobalNamespace::HowToPlayViewController>,
            pub _healthWarningDisplayViewController: __il::Gc<crate::GlobalNamespace::HealthWarningDisplayViewController>,
            pub _privacyPolicyNoticeDisplayViewController: __il::Gc<crate::GlobalNamespace::PrivacyPolicyNoticeDisplayViewController>,
            pub _eulaDisplayViewController: __il::Gc<crate::GlobalNamespace::EulaDisplayViewController>,
            pub _licensesDisplayViewController: __il::Gc<crate::GlobalNamespace::LicensesDisplayViewController>,
            pub didSelectHelpSubMenuEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::ViewController>>>,
            pub _viewControllers: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<crate::HMUI::ViewController>, __il::Gc<__il::Il2CppString>>>>,
        }
        consts {
            kEulaMenu: &'static str = "EULA_MENU";
            kHealthWarningMenu: &'static str = "HEALTH_AND_SAFETY_MENU";
            kHowToPlayMenu: &'static str = "LABEL_HOW_TO_PLAY";
            kLicensesMenu: &'static str = "SOFTWARE_LICENSES";
            kPrivacyPolicyMenu: &'static str = "PRIVACY_POLICY_MENU";
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleHelpMenuSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellIdx: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectHelpSubMenuEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::ViewController>>>);
            inst fn remove_didSelectHelpSubMenuEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::ViewController>>>);
        }
    }
}
