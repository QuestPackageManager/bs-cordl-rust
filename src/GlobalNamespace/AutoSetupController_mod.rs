use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AutoSetupController")]
cordl_type! {
    #[il2cpp("", "AutoSetupController", feature = "AutoSetupController")]
    class AutoSetupController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _closeButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _selectBasedOnSuggestionsToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _autoStartWhenAllReadyToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _forceAutoStartAfterSongSelectionToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _randomSongIfNoneSuggestedToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::AutoSetupData>>>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub _autoSetupData: __il::Gc<crate::GlobalNamespace::AutoSetupData>,
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Setup(autoSetupData: __il::Gc<crate::GlobalNamespace::AutoSetupData>);
            inst fn _OnEnable_b__12_0() = "<OnEnable>b__12_0";
            inst fn _OnEnable_b__12_1(isOn: bool) = "<OnEnable>b__12_1";
            inst fn _OnEnable_b__12_2(isOn: bool) = "<OnEnable>b__12_2";
            inst fn _OnEnable_b__12_3(isOn: bool) = "<OnEnable>b__12_3";
            inst fn _OnEnable_b__12_4(isOn: bool) = "<OnEnable>b__12_4";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::AutoSetupData>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::AutoSetupData>>>);
        }
    }
}
