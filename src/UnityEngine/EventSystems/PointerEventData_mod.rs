use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+PointerEventData")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "PointerEventData", feature = "UnityEngine+EventSystems+PointerEventData")]
    class PointerEventData: crate::UnityEngine::EventSystems::BaseEventData {
        fields {
            pub _pointerEnter_k__BackingField: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_PointerPress: __il::Gc<crate::UnityEngine::GameObject>,
            pub _lastPress_k__BackingField: __il::Gc<crate::UnityEngine::GameObject>,
            pub _rawPointerPress_k__BackingField: __il::Gc<crate::UnityEngine::GameObject>,
            pub _pointerDrag_k__BackingField: __il::Gc<crate::UnityEngine::GameObject>,
            pub _pointerClick_k__BackingField: __il::Gc<crate::UnityEngine::GameObject>,
            pub _pointerCurrentRaycast_k__BackingField: crate::UnityEngine::EventSystems::RaycastResult,
            pub _pointerPressRaycast_k__BackingField: crate::UnityEngine::EventSystems::RaycastResult,
            pub hovered: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _eligibleForClick_k__BackingField: bool,
            pub _displayIndex_k__BackingField: i32,
            pub _pointerId_k__BackingField: i32,
            pub _position_k__BackingField: crate::UnityEngine::Vector2,
            pub _delta_k__BackingField: crate::UnityEngine::Vector2,
            pub _pressPosition_k__BackingField: crate::UnityEngine::Vector2,
            pub _worldPosition_k__BackingField: crate::UnityEngine::Vector3,
            pub _worldNormal_k__BackingField: crate::UnityEngine::Vector3,
            pub _clickTime_k__BackingField: f32,
            pub _clickCount_k__BackingField: i32,
            pub _scrollDelta_k__BackingField: crate::UnityEngine::Vector2,
            pub _useDragThreshold_k__BackingField: bool,
            pub _dragging_k__BackingField: bool,
            pub _button_k__BackingField: crate::UnityEngine::EventSystems::PointerEventData_InputButton,
            pub _pressure_k__BackingField: f32,
            pub _tangentialPressure_k__BackingField: f32,
            pub _altitudeAngle_k__BackingField: f32,
            pub _azimuthAngle_k__BackingField: f32,
            pub _twist_k__BackingField: f32,
            pub _tilt_k__BackingField: crate::UnityEngine::Vector2,
            pub _penStatus_k__BackingField: crate::UnityEngine::PenStatus,
            pub _radius_k__BackingField: crate::UnityEngine::Vector2,
            pub _radiusVariance_k__BackingField: crate::UnityEngine::Vector2,
            pub _fullyExited_k__BackingField: bool,
            pub _reentered_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+EventSystems+PointerEventData+FramePressState")]
            pub FramePressState = crate::UnityEngine::EventSystems::PointerEventData_FramePressState;
            #[cfg(feature = "UnityEngine+EventSystems+PointerEventData+InputButton")]
            pub InputButton = crate::UnityEngine::EventSystems::PointerEventData_InputButton;
        }
        methods {
            inst fn IsPointerMoving() -> bool;
            inst fn IsScrolling() -> bool;
            ctor fn New(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>) = ".ctor";
            inst fn get_altitudeAngle() -> f32;
            inst fn get_azimuthAngle() -> f32;
            inst fn get_button() -> crate::UnityEngine::EventSystems::PointerEventData_InputButton;
            inst fn get_clickCount() -> i32;
            inst fn get_clickTime() -> f32;
            inst fn get_delta() -> crate::UnityEngine::Vector2;
            inst fn get_displayIndex() -> i32;
            inst fn get_dragging() -> bool;
            inst fn get_eligibleForClick() -> bool;
            inst fn get_enterEventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_fullyExited() -> bool;
            inst fn get_lastPress() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_penStatus() -> crate::UnityEngine::PenStatus;
            inst fn get_pointerClick() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_pointerCurrentRaycast() -> crate::UnityEngine::EventSystems::RaycastResult;
            inst fn get_pointerDrag() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_pointerEnter() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_pointerId() -> i32;
            inst fn get_pointerPress() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_pointerPressRaycast() -> crate::UnityEngine::EventSystems::RaycastResult;
            inst fn get_position() -> crate::UnityEngine::Vector2;
            inst fn get_pressEventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_pressPosition() -> crate::UnityEngine::Vector2;
            inst fn get_pressure() -> f32;
            inst fn get_radius() -> crate::UnityEngine::Vector2;
            inst fn get_radiusVariance() -> crate::UnityEngine::Vector2;
            inst fn get_rawPointerPress() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_reentered() -> bool;
            inst fn get_scrollDelta() -> crate::UnityEngine::Vector2;
            inst fn get_tangentialPressure() -> f32;
            inst fn get_tilt() -> crate::UnityEngine::Vector2;
            inst fn get_twist() -> f32;
            inst fn get_useDragThreshold() -> bool;
            inst fn get_worldNormal() -> crate::UnityEngine::Vector3;
            inst fn get_worldPosition() -> crate::UnityEngine::Vector3;
            inst fn set_altitudeAngle(value: f32);
            inst fn set_azimuthAngle(value: f32);
            inst fn set_button(value: crate::UnityEngine::EventSystems::PointerEventData_InputButton);
            inst fn set_clickCount(value: i32);
            inst fn set_clickTime(value: f32);
            inst fn set_delta(value: crate::UnityEngine::Vector2);
            inst fn set_displayIndex(value: i32);
            inst fn set_dragging(value: bool);
            inst fn set_eligibleForClick(value: bool);
            inst fn set_fullyExited(value: bool);
            inst fn set_lastPress(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_penStatus(value: crate::UnityEngine::PenStatus);
            inst fn set_pointerClick(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_pointerCurrentRaycast(value: crate::UnityEngine::EventSystems::RaycastResult);
            inst fn set_pointerDrag(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_pointerEnter(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_pointerId(value: i32);
            inst fn set_pointerPress(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_pointerPressRaycast(value: crate::UnityEngine::EventSystems::RaycastResult);
            inst fn set_position(value: crate::UnityEngine::Vector2);
            inst fn set_pressPosition(value: crate::UnityEngine::Vector2);
            inst fn set_pressure(value: f32);
            inst fn set_radius(value: crate::UnityEngine::Vector2);
            inst fn set_radiusVariance(value: crate::UnityEngine::Vector2);
            inst fn set_rawPointerPress(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_reentered(value: bool);
            inst fn set_scrollDelta(value: crate::UnityEngine::Vector2);
            inst fn set_tangentialPressure(value: f32);
            inst fn set_tilt(value: crate::UnityEngine::Vector2);
            inst fn set_twist(value: f32);
            inst fn set_useDragThreshold(value: bool);
            inst fn set_worldNormal(value: crate::UnityEngine::Vector3);
            inst fn set_worldPosition(value: crate::UnityEngine::Vector3);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+PointerEventData+FramePressState")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "PointerEventData/FramePressState")]
    enum PointerEventData_FramePressState: i32 {
        NotChanged = 3i32,
        Pressed = 0i32,
        PressedAndReleased = 2i32,
        Released = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+PointerEventData+InputButton")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "PointerEventData/InputButton")]
    enum PointerEventData_InputButton: i32 {
        Left = 0i32,
        Middle = 2i32,
        Right = 1i32,
    }
}
