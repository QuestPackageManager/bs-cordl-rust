use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+ControllerButtonsMapper")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "ControllerButtonsMapper", feature = "Meta+XR+BuildingBlocks+ControllerButtonsMapper")]
    class ControllerButtonsMapper: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _buttonClickActions: __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::BuildingBlocks::ControllerButtonsMapper_ButtonClickAction>>,
        }
        consts {
            UseLegacyInputSystem: bool = true;
            UseNewInputSystem: bool = true;
        }
        types {
            #[cfg(feature = "Meta+XR+BuildingBlocks+ControllerButtonsMapper+ButtonClickAction")]
            pub ButtonClickAction = crate::Meta::XR::BuildingBlocks::ControllerButtonsMapper_ButtonClickAction;
        }
        methods {
            static fn IsActionTriggered(buttonClickAction: crate::Meta::XR::BuildingBlocks::ControllerButtonsMapper_ButtonClickAction) -> bool;
            static fn IsLegacyInputActionTriggered(buttonMode: crate::Meta::XR::BuildingBlocks::ControllerButtonsMapper_ButtonClickAction_ButtonClickMode, button: crate::GlobalNamespace::OVRInput_Button) -> bool;
            static fn IsNewInputSystemActionTriggered(buttonClickAction: crate::Meta::XR::BuildingBlocks::ControllerButtonsMapper_ButtonClickAction) -> bool;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_ButtonClickActions() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::BuildingBlocks::ControllerButtonsMapper_ButtonClickAction>>;
            inst fn set_ButtonClickActions(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::BuildingBlocks::ControllerButtonsMapper_ButtonClickAction>>);
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+ControllerButtonsMapper+ButtonClickAction")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "ControllerButtonsMapper/ButtonClickAction", feature = "Meta+XR+BuildingBlocks+ControllerButtonsMapper+ButtonClickAction")]
    struct ControllerButtonsMapper_ButtonClickAction {
        fields {
            pub Title: __il::Gc<__il::Il2CppString>,
            pub Button: crate::GlobalNamespace::OVRInput_Button,
            pub ButtonMode: crate::Meta::XR::BuildingBlocks::ControllerButtonsMapper_ButtonClickAction_ButtonClickMode,
            pub InputActionReference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub CallbackWithContext: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub Callback: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
        }
        types {
            #[cfg(feature = "Meta+XR+BuildingBlocks+ControllerButtonsMapper+ButtonClickAction+ButtonClickMode")]
            pub ButtonClickMode = crate::Meta::XR::BuildingBlocks::ControllerButtonsMapper_ButtonClickAction_ButtonClickMode;
        }
        methods {
            inst fn OnCallbackWithContext(callbackContext: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
        }
    }
}
#[cfg(
    feature = "cordl_class_Meta+XR+BuildingBlocks+ControllerButtonsMapper+ButtonClickAction+ButtonClickMode"
)]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "ControllerButtonsMapper/ButtonClickAction/ButtonClickMode")]
    enum ControllerButtonsMapper_ButtonClickAction_ButtonClickMode: i32 {
        OnButton = 2i32,
        OnButtonDown = 1i32,
        OnButtonUp = 0i32,
    }
}
