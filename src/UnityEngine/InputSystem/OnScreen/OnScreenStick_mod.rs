use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+OnScreen+OnScreenStick")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.OnScreen", "OnScreenStick", feature = "UnityEngine+InputSystem+OnScreen+OnScreenStick")]
    class OnScreenStick: crate::UnityEngine::InputSystem::OnScreen::OnScreenControl, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerDownHandler,
            crate::UnityEngine::EventSystems::IPointerUpHandler,
        }
        fields {
            pub m_MovementRange: f32,
            pub m_DynamicOriginRange: f32,
            pub m_ControlPath: __il::Gc<__il::Il2CppString>,
            pub m_Behaviour: crate::UnityEngine::InputSystem::OnScreen::OnScreenStick_Behaviour,
            pub m_UseIsolatedInputActions: bool,
            pub m_PointerDownAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_PointerMoveAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_StartPos: crate::UnityEngine::Vector3,
            pub m_PointerDownPos: crate::UnityEngine::Vector2,
            pub m_RaycastResults: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>,
            pub m_PointerEventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>,
            pub m_TouchControl: __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>,
            pub m_IsIsolationActive: bool,
        }
        consts {
            kDynamicOriginClickable: &'static str = "DynamicOriginClickable";
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+OnScreen+OnScreenStick+Behaviour")]
            pub Behaviour = crate::UnityEngine::InputSystem::OnScreen::OnScreenStick_Behaviour;
        }
        methods {
            inst fn BeginInteraction(pointerPosition: crate::UnityEngine::Vector2, uiCamera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn DrawGizmoCircle(center: crate::UnityEngine::Vector2, radius: f32);
            inst fn EndInteraction();
            inst fn GetCameraFromCanvas() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn MoveStick(pointerPosition: crate::UnityEngine::Vector2, uiCamera: __il::Gc<crate::UnityEngine::Camera>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnDrawGizmosSelected();
            inst fn OnPointerChanged(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnPointerDown_InputAction_CallbackContext1(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext) = "OnPointerDown";
            inst fn OnPointerDown_PointerEventData0(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) = "OnPointerDown";
            inst fn OnPointerMove(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnPointerUp_InputAction_CallbackContext1(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext) = "OnPointerUp";
            inst fn OnPointerUp_PointerEventData0(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) = "OnPointerUp";
            inst fn Start();
            inst fn UpdateDynamicOriginClickableArea();
            inst fn _ctor() = ".ctor";
            inst fn get_behaviour() -> crate::UnityEngine::InputSystem::OnScreen::OnScreenStick_Behaviour;
            virtual(4) fn get_controlPathInternal() -> __il::Gc<__il::Il2CppString>;
            inst fn get_dynamicOriginRange() -> f32;
            inst fn get_movementRange() -> f32;
            inst fn get_useIsolatedInputActions() -> bool;
            inst fn set_behaviour(value: crate::UnityEngine::InputSystem::OnScreen::OnScreenStick_Behaviour);
            virtual(5) fn set_controlPathInternal(value: __il::Gc<__il::Il2CppString>);
            inst fn set_dynamicOriginRange(value: f32);
            inst fn set_movementRange(value: f32);
            inst fn set_useIsolatedInputActions(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+OnScreen+OnScreenStick+Behaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.OnScreen", "OnScreenStick/Behaviour")]
    enum OnScreenStick_Behaviour: i32 {
        ExactPositionWithDynamicOrigin = 2i32,
        ExactPositionWithStaticOrigin = 1i32,
        RelativePositionWithStaticOrigin = 0i32,
    }
}
