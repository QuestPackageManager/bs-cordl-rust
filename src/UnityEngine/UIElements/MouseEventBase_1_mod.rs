use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseEventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseEventBase`1", feature = "UnityEngine+UIElements+MouseEventBase_1")]
    class MouseEventBase_1<T>: crate::UnityEngine::UIElements::EventBase_1<T>, fields_at = 0x64 {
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
            pub _UnityEngine_UIElements_IMouseEventInternal_triggeredByOS_k__BackingField: bool,
            pub _UnityEngine_UIElements_IMouseEventInternal_sourcePointerEvent_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>,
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
            inst fn UnityEngine_UIElements_IMouseEventInternal_get_triggeredByOS() -> bool = "UnityEngine.UIElements.IMouseEventInternal.get_triggeredByOS";
            inst fn UnityEngine_UIElements_IMouseEventInternal_set_sourcePointerEvent(value: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) = "UnityEngine.UIElements.IMouseEventInternal.set_sourcePointerEvent";
            inst fn UnityEngine_UIElements_IMouseEventInternal_set_triggeredByOS(value: bool) = "UnityEngine.UIElements.IMouseEventInternal.set_triggeredByOS";
            inst fn UnityEngine_UIElements_IPointerOrMouseEvent_get_pointerId() -> i32 = "UnityEngine.UIElements.IPointerOrMouseEvent.get_pointerId";
            inst fn UnityEngine_UIElements_IPointerOrMouseEvent_get_position() -> crate::UnityEngine::Vector3 = "UnityEngine.UIElements.IPointerOrMouseEvent.get_position";
            inst fn _ctor() = ".ctor";
            inst fn get_button() -> i32;
            inst fn get_clickCount() -> i32;
            virtual(11) fn get_currentTarget() -> __il::Gc<crate::UnityEngine::UIElements::IEventHandler>;
            inst fn get_localMousePosition() -> crate::UnityEngine::Vector2;
            inst fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            inst fn get_mouseDelta() -> crate::UnityEngine::Vector2;
            inst fn get_mousePosition() -> crate::UnityEngine::Vector2;
            inst fn get_pressedButtons() -> i32;
            inst fn set_button(value: i32);
            inst fn set_clickCount(value: i32);
            virtual(12) fn set_currentTarget(value: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>);
            inst fn set_localMousePosition(value: crate::UnityEngine::Vector2);
            inst fn set_modifiers(value: crate::UnityEngine::EventModifiers);
            inst fn set_mouseDelta(value: crate::UnityEngine::Vector2);
            inst fn set_mousePosition(value: crate::UnityEngine::Vector2);
            inst fn set_pressedButtons(value: i32);
        }
    }
}
