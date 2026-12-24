use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+VirtualMouseInput")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "VirtualMouseInput", feature = "UnityEngine+InputSystem+UI+VirtualMouseInput")]
    class VirtualMouseInput: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_CursorMode: crate::UnityEngine::InputSystem::UI::VirtualMouseInput_CursorMode,
            pub m_CursorGraphic: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub m_CursorTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_CursorSpeed: f32,
            pub m_ScrollSpeed: f32,
            pub m_StickAction: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_LeftButtonAction: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_MiddleButtonAction: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_RightButtonAction: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_ForwardButtonAction: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_BackButtonAction: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_ScrollWheelAction: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_Canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub m_CanvasScaler: __il::Gc<crate::UnityEngine::UI::CanvasScaler>,
            pub m_VirtualMouse: __il::Gc<crate::UnityEngine::InputSystem::Mouse>,
            pub m_SystemMouse: __il::Gc<crate::UnityEngine::InputSystem::Mouse>,
            pub m_AfterInputUpdateDelegate: __il::Gc<crate::System::Action>,
            pub m_ButtonActionTriggeredDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_LastTime: f64,
            pub m_LastStickValue: crate::UnityEngine::Vector2,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+UI+VirtualMouseInput+CursorMode")]
            pub CursorMode = crate::UnityEngine::InputSystem::UI::VirtualMouseInput_CursorMode;
        }
        methods {
            ctor fn New();
            inst fn OnAfterInputUpdate();
            inst fn OnButtonActionTriggered(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnDisable();
            inst fn OnEnable();
            static fn SetAction(field: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionProperty>, value: crate::UnityEngine::InputSystem::InputActionProperty);
            static fn SetActionCallback(field: crate::UnityEngine::InputSystem::InputActionProperty, callback: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>, install: bool);
            inst fn TryEnableHardwareCursor();
            inst fn TryFindCanvas();
            inst fn UpdateMotion();
            inst fn _ctor() = ".ctor";
            inst fn get_backButtonAction() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_cursorGraphic() -> __il::Gc<crate::UnityEngine::UI::Graphic>;
            inst fn get_cursorMode() -> crate::UnityEngine::InputSystem::UI::VirtualMouseInput_CursorMode;
            inst fn get_cursorSpeed() -> f32;
            inst fn get_cursorTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_forwardButtonAction() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_leftButtonAction() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_middleButtonAction() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_rightButtonAction() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_scrollSpeed() -> f32;
            inst fn get_scrollWheelAction() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_stickAction() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_virtualMouse() -> __il::Gc<crate::UnityEngine::InputSystem::Mouse>;
            inst fn set_backButtonAction(value: crate::UnityEngine::InputSystem::InputActionProperty);
            inst fn set_cursorGraphic(value: __il::Gc<crate::UnityEngine::UI::Graphic>);
            inst fn set_cursorMode(value: crate::UnityEngine::InputSystem::UI::VirtualMouseInput_CursorMode);
            inst fn set_cursorSpeed(value: f32);
            inst fn set_cursorTransform(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_forwardButtonAction(value: crate::UnityEngine::InputSystem::InputActionProperty);
            inst fn set_leftButtonAction(value: crate::UnityEngine::InputSystem::InputActionProperty);
            inst fn set_middleButtonAction(value: crate::UnityEngine::InputSystem::InputActionProperty);
            inst fn set_rightButtonAction(value: crate::UnityEngine::InputSystem::InputActionProperty);
            inst fn set_scrollSpeed(value: f32);
            inst fn set_scrollWheelAction(value: crate::UnityEngine::InputSystem::InputActionProperty);
            inst fn set_stickAction(value: crate::UnityEngine::InputSystem::InputActionProperty);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+VirtualMouseInput+CursorMode")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "VirtualMouseInput/CursorMode")]
    enum VirtualMouseInput_CursorMode: i32 {
        HardwareCursorIfAvailable = 1i32,
        SoftwareCursor = 0i32,
    }
}
