use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OptionsViewController")]
cordl_type! {
    #[il2cpp("", "OptionsViewController", feature = "OptionsViewController")]
    class OptionsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _editAvatarButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _playerOptionsButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _settingsButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OptionsViewController_OptionsButton>>,
        }
        types {
            #[cfg(feature = "OptionsViewController+OptionsButton")]
            pub OptionsButton = crate::GlobalNamespace::OptionsViewController_OptionsButton;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _DidActivate_b__7_0() = "<DidActivate>b__7_0";
            inst fn _DidActivate_b__7_1() = "<DidActivate>b__7_1";
            inst fn _DidActivate_b__7_2() = "<DidActivate>b__7_2";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OptionsViewController_OptionsButton>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OptionsViewController_OptionsButton>>);
        }
    }
}
#[cfg(feature = "cordl_class_OptionsViewController+OptionsButton")]
cordl_type! {
    #[il2cpp("", "OptionsViewController/OptionsButton")]
    enum OptionsViewController_OptionsButton: i32 {
        EditAvatar = 0i32,
        PlayerOptions = 1i32,
        Settings = 2i32,
    }
}
