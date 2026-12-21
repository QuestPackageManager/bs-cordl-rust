use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelEventHandler", feature = "UnityEngine+UIElements+PanelEventHandler")]
    class PanelEventHandler: crate::UnityEngine::EventSystems::UIBehaviour {
        implements {
            crate::UnityEngine::EventSystems::ICancelHandler,
            crate::UnityEngine::EventSystems::IDeselectHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IMoveHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::IPointerDownHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
            crate::UnityEngine::EventSystems::IPointerMoveHandler,
            crate::UnityEngine::EventSystems::IPointerUpHandler,
            crate::UnityEngine::EventSystems::IScrollHandler,
            crate::UnityEngine::EventSystems::ISelectHandler,
            crate::UnityEngine::EventSystems::ISubmitHandler,
            crate::UnityEngine::UIElements::IRuntimePanelComponent,
        }
        fields {
            pub m_Panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>,
            pub m_PointerEvent: __il::Gc<crate::UnityEngine::UIElements::PanelEventHandler_PointerEvent>,
            pub m_LastClickTime: f32,
            pub m_Selecting: bool,
            pub m_Event: __il::Gc<crate::UnityEngine::Event>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+PanelEventHandler+PointerEvent")]
            pub PointerEvent = crate::UnityEngine::UIElements::PanelEventHandler_PointerEvent;
            #[cfg(feature = "UnityEngine+UIElements+PanelEventHandler+PointerEventType")]
            pub PointerEventType = crate::UnityEngine::UIElements::PanelEventHandler_PointerEventType;
        }
        methods {
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnCancel(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn OnDeselect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(7) fn OnDisable();
            inst fn OnElementBlur(e: __il::Gc<crate::UnityEngine::UIElements::BlurEvent>);
            inst fn OnElementFocus(e: __il::Gc<crate::UnityEngine::UIElements::FocusEvent>);
            virtual(5) fn OnEnable();
            inst fn OnMove(eventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>);
            inst fn OnPanelDestroyed();
            inst fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerMove(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnScroll(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnSelect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn OnSubmit(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn ProcessImguiEvents(target: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
            inst fn ProcessKeyboardEvent(e: __il::Gc<crate::UnityEngine::Event>, target: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
            inst fn ProcessTabEvent(e: __il::Gc<crate::UnityEngine::Event>, target: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
            inst fn ReadPointerData(pe: __il::Gc<crate::UnityEngine::UIElements::PanelEventHandler_PointerEvent>, eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, eventType: crate::UnityEngine::UIElements::PanelEventHandler_PointerEventType) -> bool;
            inst fn RegisterCallbacks();
            inst fn SendEvent_BaseEventData0(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>, sourceEventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "SendEvent";
            inst fn SendEvent_Event1(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>, sourceEvent: __il::Gc<crate::UnityEngine::Event>) = "SendEvent";
            inst fn SendKeyDownEvent(e: __il::Gc<crate::UnityEngine::Event>, target: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
            inst fn SendKeyUpEvent(e: __il::Gc<crate::UnityEngine::Event>, target: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
            inst fn SendTabEvent(e: __il::Gc<crate::UnityEngine::Event>, direction: crate::UnityEngine::UIElements::NavigationMoveEvent_Direction, target: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
            inst fn UnregisterCallbacks();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_currentFocusedElement() -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            inst fn get_eventSystem() -> __il::Gc<crate::UnityEngine::EventSystems::EventSystem>;
            inst fn get_isCurrentFocusedPanel() -> bool;
            inst fn get_panel() -> __il::Gc<crate::UnityEngine::UIElements::IPanel>;
            inst fn get_selectableGameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn set_panel(value: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelEventHandler+PointerEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelEventHandler/PointerEvent", feature = "UnityEngine+UIElements+PanelEventHandler+PointerEvent")]
    class PanelEventHandler_PointerEvent: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IPointerEvent,
        }
        fields {
            pub _pointerId_k__BackingField: i32,
            pub _pointerType_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _isPrimary_k__BackingField: bool,
            pub _button_k__BackingField: i32,
            pub _pressedButtons_k__BackingField: i32,
            pub _position_k__BackingField: crate::UnityEngine::Vector3,
            pub _localPosition_k__BackingField: crate::UnityEngine::Vector3,
            pub _deltaPosition_k__BackingField: crate::UnityEngine::Vector3,
            pub _deltaTime_k__BackingField: f32,
            pub _clickCount_k__BackingField: i32,
            pub _pressure_k__BackingField: f32,
            pub _tangentialPressure_k__BackingField: f32,
            pub _altitudeAngle_k__BackingField: f32,
            pub _azimuthAngle_k__BackingField: f32,
            pub _twist_k__BackingField: f32,
            pub _tilt_k__BackingField: crate::UnityEngine::Vector2,
            pub _penStatus_k__BackingField: crate::UnityEngine::PenStatus,
            pub _radius_k__BackingField: crate::UnityEngine::Vector2,
            pub _radiusVariance_k__BackingField: crate::UnityEngine::Vector2,
            pub _modifiers_k__BackingField: crate::UnityEngine::EventModifiers,
        }
        methods {
            ctor fn New();
            inst fn Read(_cordl_self: __il::Gc<crate::UnityEngine::UIElements::PanelEventHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, eventType: crate::UnityEngine::UIElements::PanelEventHandler_PointerEventType);
            inst fn SetPosition(positionOverride: crate::UnityEngine::Vector3, deltaOverride: crate::UnityEngine::Vector3);
            static fn _Read_g__InRange_90_0(i: i32, start: i32, count: i32) -> bool = "<Read>g__InRange|90_0";
            inst fn _ctor() = ".ctor";
            inst fn get_actionKey() -> bool;
            inst fn get_altKey() -> bool;
            inst fn get_altitudeAngle() -> f32;
            inst fn get_azimuthAngle() -> f32;
            inst fn get_button() -> i32;
            inst fn get_clickCount() -> i32;
            inst fn get_commandKey() -> bool;
            inst fn get_ctrlKey() -> bool;
            inst fn get_deltaPosition() -> crate::UnityEngine::Vector3;
            inst fn get_deltaTime() -> f32;
            inst fn get_isPrimary() -> bool;
            inst fn get_localPosition() -> crate::UnityEngine::Vector3;
            inst fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            inst fn get_penStatus() -> crate::UnityEngine::PenStatus;
            inst fn get_pointerId() -> i32;
            inst fn get_pointerType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_pressedButtons() -> i32;
            inst fn get_pressure() -> f32;
            inst fn get_radius() -> crate::UnityEngine::Vector2;
            inst fn get_radiusVariance() -> crate::UnityEngine::Vector2;
            inst fn get_shiftKey() -> bool;
            inst fn get_tangentialPressure() -> f32;
            inst fn get_tilt() -> crate::UnityEngine::Vector2;
            inst fn get_twist() -> f32;
            inst fn set_altitudeAngle(value: f32);
            inst fn set_azimuthAngle(value: f32);
            inst fn set_button(value: i32);
            inst fn set_clickCount(value: i32);
            inst fn set_deltaPosition(value: crate::UnityEngine::Vector3);
            inst fn set_deltaTime(value: f32);
            inst fn set_isPrimary(value: bool);
            inst fn set_localPosition(value: crate::UnityEngine::Vector3);
            inst fn set_modifiers(value: crate::UnityEngine::EventModifiers);
            inst fn set_penStatus(value: crate::UnityEngine::PenStatus);
            inst fn set_pointerId(value: i32);
            inst fn set_pointerType(value: __il::Gc<__il::Il2CppString>);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_pressedButtons(value: i32);
            inst fn set_pressure(value: f32);
            inst fn set_radius(value: crate::UnityEngine::Vector2);
            inst fn set_radiusVariance(value: crate::UnityEngine::Vector2);
            inst fn set_tangentialPressure(value: f32);
            inst fn set_tilt(value: crate::UnityEngine::Vector2);
            inst fn set_twist(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelEventHandler+PointerEventType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelEventHandler/PointerEventType")]
    enum PanelEventHandler_PointerEventType: i32 {
        Default = 0i32,
        Down = 1i32,
        Up = 2i32,
    }
}
