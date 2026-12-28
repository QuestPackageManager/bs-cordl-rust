use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SettingsNavigationController")]
cordl_type! {
    #[il2cpp("", "SettingsNavigationController", feature = "SettingsNavigationController")]
    class SettingsNavigationController: crate::HMUI::NavigationController, marker = UnityObject {
        fields {
            pub _okButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _applyButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _cancelButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::SettingsNavigationController_FinishAction>>,
        }
        types {
            #[cfg(feature = "SettingsNavigationController+FinishAction")]
            pub FinishAction = crate::GlobalNamespace::SettingsNavigationController_FinishAction;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleFinishButton(finishAction: crate::GlobalNamespace::SettingsNavigationController_FinishAction);
            ctor fn New();
            inst fn _DidActivate_b__7_0() = "<DidActivate>b__7_0";
            inst fn _DidActivate_b__7_1() = "<DidActivate>b__7_1";
            inst fn _DidActivate_b__7_2() = "<DidActivate>b__7_2";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::SettingsNavigationController_FinishAction>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::SettingsNavigationController_FinishAction>>);
        }
    }
}
#[cfg(feature = "cordl_class_SettingsNavigationController+FinishAction")]
cordl_type! {
    #[il2cpp("", "SettingsNavigationController/FinishAction")]
    enum SettingsNavigationController_FinishAction: i32 {
        _cordl_Ok = 0i32 => "Ok",
        Cancel = 1i32,
        Apply = 2i32,
    }
}
