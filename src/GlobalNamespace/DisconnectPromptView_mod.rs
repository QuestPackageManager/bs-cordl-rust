use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisconnectPromptView")]
cordl_type! {
    #[il2cpp("", "DisconnectPromptView", feature = "DisconnectPromptView")]
    class DisconnectPromptView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _presentPanelAnimation: __il::Gc<crate::HMUI::PanelAnimationSO>,
            pub _dismissPanelAnimation: __il::Gc<crate::HMUI::PanelAnimationSO>,
            pub _promptGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _yesButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _noButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub didViewFinishEvent: __il::Gc<crate::System::Action_1<bool>>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            inst fn Hide(finishedCallback: __il::Gc<crate::System::Action>);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Show();
            inst fn _OnEnable_b__9_0() = "<OnEnable>b__9_0";
            inst fn _OnEnable_b__9_1() = "<OnEnable>b__9_1";
            inst fn _ctor() = ".ctor";
            inst fn add_didViewFinishEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn remove_didViewFinishEvent(value: __il::Gc<crate::System::Action_1<bool>>);
        }
    }
}
