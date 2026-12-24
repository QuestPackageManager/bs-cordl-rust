use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerEventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerEventBase`1", feature = "UnityEngine+UIElements+PointerEventBase_1")]
    class PointerEventBase_1<T>: crate::UnityEngine::UIElements::EventBase_1<T>, fields_at = 0x64, contract = PointerEventBase_1_Methods {
        implements {
            crate::UnityEngine::UIElements::IPointerEvent,
            crate::UnityEngine::UIElements::IPointerEventInternal,
            crate::UnityEngine::UIElements::IPointerOrMouseEvent,
        }
        fields {
            pub m_AltitudeNeedsConversion: bool,
            pub m_AzimuthNeedsConversion: bool,
            pub m_AltitudeAngle: f32,
            pub m_AzimuthAngle: f32,
            pub m_TiltNeeded: bool,
            pub m_Tilt: crate::UnityEngine::Vector2,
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
            pub _twist_k__BackingField: f32,
            pub _penStatus_k__BackingField: crate::UnityEngine::PenStatus,
            pub _radius_k__BackingField: crate::UnityEngine::Vector2,
            pub _radiusVariance_k__BackingField: crate::UnityEngine::Vector2,
            pub _modifiers_k__BackingField: crate::UnityEngine::EventModifiers,
            pub _compatibilityMouseEvent_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>,
            pub _displayIndex_k__BackingField: i32,
            pub _recomputeTopElementUnderPointer_k__BackingField: bool,
            pub _panelRay_k__BackingField: crate::System::Nullable_1<crate::UnityEngine::Ray>,
        }
        consts {
            k_DefaultButtonPressure: f32 = 0.5f32;
        }
        methods {
            static fn AzimuthAndAlitutudeToTilt(altitude: f32, azimuth: f32) -> crate::UnityEngine::Vector2;
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            virtual(45) fn GetPooledCompatibilityMouseEvent() -> __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>;
            static fn GetPooled_Event0(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> T = "GetPooled";
            static fn GetPooled_EventType_Vector3_Vector2_i32_i32_EventModifiers_i32_1(eventType: crate::UnityEngine::EventType, mousePosition: crate::UnityEngine::Vector3, delta: crate::UnityEngine::Vector2, button: i32, clickCount: i32, modifiers: crate::UnityEngine::EventModifiers, displayIndex: i32) -> T = "GetPooled";
            static fn GetPooled_IPointerEvent6(triggerEvent: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> T = "GetPooled";
            static fn GetPooled_IPointerEvent_Vector2_i32_5(triggerEvent: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>, position: crate::UnityEngine::Vector2, pointerId: i32) -> T = "GetPooled";
            static fn GetPooled_PenData_EventModifiers_i32_3(pen: crate::UnityEngine::PenData, modifiers: crate::UnityEngine::EventModifiers, displayIndex: i32) -> T = "GetPooled";
            static fn GetPooled_PointerEvent_Vector3_i32_f32_4(pointerEvent: crate::UnityEngine::InputForUI::PointerEvent, position: crate::UnityEngine::Vector3, pointerId: i32, deltaTime: f32) -> T = "GetPooled";
            static fn GetPooled_Touch_i32_EventModifiers_i32_2(touch: crate::UnityEngine::Touch, pointerId: i32, modifiers: crate::UnityEngine::EventModifiers, displayIndex: i32) -> T = "GetPooled";
            virtual(13) fn Init();
            static fn IsMouse(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> bool;
            static fn IsTouch(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> bool;
            inst fn LocalInit();
            ctor fn New();
            virtual(9) fn PostDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            virtual(7) fn PreDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            static fn TiltToAltitude(tilt: crate::UnityEngine::Vector2) -> f32;
            static fn TiltToAzimuth(tilt: crate::UnityEngine::Vector2) -> f32;
            inst fn UnityEngine_UIElements_IPointerEventInternal_get_compatibilityMouseEvent() -> __il::Gc<crate::UnityEngine::UIElements::IMouseEvent> = "UnityEngine.UIElements.IPointerEventInternal.get_compatibilityMouseEvent";
            inst fn UnityEngine_UIElements_IPointerOrMouseEvent_get_panelRay() -> crate::System::Nullable_1<crate::UnityEngine::Ray> = "UnityEngine.UIElements.IPointerOrMouseEvent.get_panelRay";
            inst fn UnityEngine_UIElements_IPointerOrMouseEvent_set_deltaPosition(value: crate::UnityEngine::Vector3) = "UnityEngine.UIElements.IPointerOrMouseEvent.set_deltaPosition";
            inst fn _ctor() = ".ctor";
            inst fn get_actionKey() -> bool;
            inst fn get_altKey() -> bool;
            inst fn get_altitudeAngle() -> f32;
            inst fn get_azimuthAngle() -> f32;
            inst fn get_button() -> i32;
            inst fn get_clickCount() -> i32;
            inst fn get_commandKey() -> bool;
            inst fn get_compatibilityMouseEvent() -> __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>;
            inst fn get_ctrlKey() -> bool;
            virtual(11) fn get_currentTarget() -> __il::Gc<crate::UnityEngine::UIElements::IEventHandler>;
            inst fn get_deltaPosition() -> crate::UnityEngine::Vector3;
            inst fn get_deltaTime() -> f32;
            inst fn get_isPrimary() -> bool;
            inst fn get_localPosition() -> crate::UnityEngine::Vector3;
            inst fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            inst fn get_panelRay() -> crate::System::Nullable_1<crate::UnityEngine::Ray>;
            inst fn get_penStatus() -> crate::UnityEngine::PenStatus;
            inst fn get_pointerId() -> i32;
            inst fn get_pointerType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_pressedButtons() -> i32;
            inst fn get_pressure() -> f32;
            inst fn get_radius() -> crate::UnityEngine::Vector2;
            inst fn get_radiusVariance() -> crate::UnityEngine::Vector2;
            inst fn get_recomputeTopElementUnderPointer() -> bool;
            inst fn get_shiftKey() -> bool;
            inst fn get_tangentialPressure() -> f32;
            inst fn get_tilt() -> crate::UnityEngine::Vector2;
            inst fn get_twist() -> f32;
            inst fn set_altitudeAngle(value: f32);
            inst fn set_azimuthAngle(value: f32);
            inst fn set_button(value: i32);
            inst fn set_clickCount(value: i32);
            inst fn set_compatibilityMouseEvent(value: __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>);
            virtual(12) fn set_currentTarget(value: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>);
            inst fn set_deltaPosition(value: crate::UnityEngine::Vector3);
            inst fn set_deltaTime(value: f32);
            inst fn set_displayIndex(value: i32);
            inst fn set_isPrimary(value: bool);
            inst fn set_localPosition(value: crate::UnityEngine::Vector3);
            inst fn set_modifiers(value: crate::UnityEngine::EventModifiers);
            inst fn set_panelRay(value: crate::System::Nullable_1<crate::UnityEngine::Ray>);
            inst fn set_penStatus(value: crate::UnityEngine::PenStatus);
            inst fn set_pointerId(value: i32);
            inst fn set_pointerType(value: __il::Gc<__il::Il2CppString>);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_pressedButtons(value: i32);
            inst fn set_pressure(value: f32);
            inst fn set_radius(value: crate::UnityEngine::Vector2);
            inst fn set_radiusVariance(value: crate::UnityEngine::Vector2);
            inst fn set_recomputeTopElementUnderPointer(value: bool);
            inst fn set_tangentialPressure(value: f32);
            inst fn set_tilt(value: crate::UnityEngine::Vector2);
            inst fn set_twist(value: f32);
        }
    }
}
