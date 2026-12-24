use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseEventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseEventBase`1", feature = "UnityEngine+UIElements+MouseEventBase_1")]
    class MouseEventBase_1<T>: crate::UnityEngine::UIElements::EventBase_1<T>, fields_at = 0x64, contract = MouseEventBase_1_Methods {
        implements {
            crate::UnityEngine::UIElements::IMouseEvent,
            crate::UnityEngine::UIElements::IMouseEventInternal,
            crate::UnityEngine::UIElements::IPointerOrMouseEvent,
        }
        fields {
            pub _modifiers_k__BackingField: crate::UnityEngine::EventModifiers,
            pub _mousePosition_k__BackingField: crate::UnityEngine::Vector2,
            pub _localMousePosition_k__BackingField: crate::UnityEngine::Vector2,
            pub _mouseDelta_k__BackingField: crate::UnityEngine::Vector2,
            pub _clickCount_k__BackingField: i32,
            pub _button_k__BackingField: i32,
            pub _pressedButtons_k__BackingField: i32,
            pub _sourcePointerEvent_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>,
            pub _recomputeTopElementUnderMouse_k__BackingField: bool,
            pub _panelRay_k__BackingField: crate::System::Nullable_1<crate::UnityEngine::Ray>,
        }
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn GetPooled_Event0(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> T = "GetPooled";
            static fn GetPooled_IMouseEvent2(triggerEvent: __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>) -> T = "GetPooled";
            static fn GetPooled_IMouseEvent_Vector2_1(triggerEvent: __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>, mousePosition: crate::UnityEngine::Vector2) -> T = "GetPooled";
            static fn GetPooled_IPointerEvent3(pointerEvent: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> T = "GetPooled";
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            virtual(9) fn PostDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            virtual(7) fn PreDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn UnityEngine_UIElements_IMouseEventInternal_get_sourcePointerEvent() -> __il::Gc<crate::UnityEngine::UIElements::IPointerEvent> = "UnityEngine.UIElements.IMouseEventInternal.get_sourcePointerEvent";
            inst fn UnityEngine_UIElements_IPointerOrMouseEvent_get_panelRay() -> crate::System::Nullable_1<crate::UnityEngine::Ray> = "UnityEngine.UIElements.IPointerOrMouseEvent.get_panelRay";
            inst fn UnityEngine_UIElements_IPointerOrMouseEvent_get_position() -> crate::UnityEngine::Vector3 = "UnityEngine.UIElements.IPointerOrMouseEvent.get_position";
            inst fn UnityEngine_UIElements_IPointerOrMouseEvent_set_deltaPosition(value: crate::UnityEngine::Vector3) = "UnityEngine.UIElements.IPointerOrMouseEvent.set_deltaPosition";
            inst fn _ctor() = ".ctor";
            inst fn get_button() -> i32;
            inst fn get_clickCount() -> i32;
            inst fn get_commandKey() -> bool;
            inst fn get_ctrlKey() -> bool;
            virtual(11) fn get_currentTarget() -> __il::Gc<crate::UnityEngine::UIElements::IEventHandler>;
            inst fn get_localMousePosition() -> crate::UnityEngine::Vector2;
            inst fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            inst fn get_mouseDelta() -> crate::UnityEngine::Vector2;
            inst fn get_mousePosition() -> crate::UnityEngine::Vector2;
            inst fn get_panelRay() -> crate::System::Nullable_1<crate::UnityEngine::Ray>;
            inst fn get_pressedButtons() -> i32;
            inst fn get_recomputeTopElementUnderMouse() -> bool;
            inst fn get_sourcePointerEvent() -> __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>;
            inst fn set_button(value: i32);
            inst fn set_clickCount(value: i32);
            virtual(12) fn set_currentTarget(value: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>);
            inst fn set_localMousePosition(value: crate::UnityEngine::Vector2);
            inst fn set_modifiers(value: crate::UnityEngine::EventModifiers);
            inst fn set_mouseDelta(value: crate::UnityEngine::Vector2);
            inst fn set_mousePosition(value: crate::UnityEngine::Vector2);
            inst fn set_panelRay(value: crate::System::Nullable_1<crate::UnityEngine::Ray>);
            inst fn set_pressedButtons(value: i32);
            inst fn set_recomputeTopElementUnderMouse(value: bool);
            inst fn set_sourcePointerEvent(value: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>);
        }
    }
}
