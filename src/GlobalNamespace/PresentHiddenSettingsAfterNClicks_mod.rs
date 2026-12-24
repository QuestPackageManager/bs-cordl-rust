use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PresentHiddenSettingsAfterNClicks")]
cordl_type! {
    #[il2cpp("", "PresentHiddenSettingsAfterNClicks", feature = "PresentHiddenSettingsAfterNClicks")]
    class PresentHiddenSettingsAfterNClicks: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _hiddenSettingsButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _hiddenSettingsViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _numberOfClicksRequired: i32,
            pub _settingsFlowCoordinator: __il::Gc<crate::GlobalNamespace::SettingsFlowCoordinator>,
            pub _currentNumberOfClicks: i32,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _OnEnable_b__6_0() = "<OnEnable>b__6_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
