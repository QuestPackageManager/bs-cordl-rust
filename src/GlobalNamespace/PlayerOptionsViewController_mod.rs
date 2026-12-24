use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerOptionsViewController")]
cordl_type! {
    #[il2cpp("", "PlayerOptionsViewController", feature = "PlayerOptionsViewController")]
    class PlayerOptionsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _playerSettingsPanelController: __il::Gc<crate::GlobalNamespace::PlayerSettingsPanelController>,
            pub _okButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _settingsChangeAnalytics: __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::ViewController>>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            ctor fn New();
            inst fn _DidActivate_b__7_0() = "<DidActivate>b__7_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::ViewController>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::ViewController>>>);
        }
    }
}
