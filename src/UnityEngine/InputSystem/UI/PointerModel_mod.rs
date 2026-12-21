use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+PointerModel")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "PointerModel", feature = "UnityEngine+InputSystem+UI+PointerModel")]
    struct PointerModel {
        fields {
            pub changedThisFrame: bool,
            pub leftButton: crate::UnityEngine::InputSystem::UI::PointerModel_ButtonState,
            pub rightButton: crate::UnityEngine::InputSystem::UI::PointerModel_ButtonState,
            pub middleButton: crate::UnityEngine::InputSystem::UI::PointerModel_ButtonState,
            pub eventData: __il::Gc<crate::UnityEngine::InputSystem::UI::ExtendedPointerEventData>,
            pub m_ScreenPosition: crate::UnityEngine::Vector2,
            pub m_ScrollDelta: crate::UnityEngine::Vector2,
            pub m_WorldPosition: crate::UnityEngine::Vector3,
            pub m_WorldOrientation: crate::UnityEngine::Quaternion,
            pub m_Pressure: f32,
            pub m_AzimuthAngle: f32,
            pub m_AltitudeAngle: f32,
            pub m_Twist: f32,
            pub m_Radius: crate::UnityEngine::Vector2,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+UI+PointerModel+ButtonState")]
            pub ButtonState = crate::UnityEngine::InputSystem::UI::PointerModel_ButtonState;
        }
        methods {
            inst fn CopyTouchOrPenStateFrom(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnFrameFinished();
            inst fn _ctor(eventData: __il::Gc<crate::UnityEngine::InputSystem::UI::ExtendedPointerEventData>) = ".ctor";
            inst fn get_altitudeAngle() -> f32;
            inst fn get_azimuthAngle() -> f32;
            inst fn get_pointerType() -> crate::UnityEngine::InputSystem::UI::UIPointerType;
            inst fn get_pressure() -> f32;
            inst fn get_radius() -> crate::UnityEngine::Vector2;
            inst fn get_screenPosition() -> crate::UnityEngine::Vector2;
            inst fn get_scrollDelta() -> crate::UnityEngine::Vector2;
            inst fn get_twist() -> f32;
            inst fn get_worldOrientation() -> crate::UnityEngine::Quaternion;
            inst fn get_worldPosition() -> crate::UnityEngine::Vector3;
            inst fn set_altitudeAngle(value: f32);
            inst fn set_azimuthAngle(value: f32);
            inst fn set_pressure(value: f32);
            inst fn set_radius(value: crate::UnityEngine::Vector2);
            inst fn set_screenPosition(value: crate::UnityEngine::Vector2);
            inst fn set_scrollDelta(value: crate::UnityEngine::Vector2);
            inst fn set_twist(value: f32);
            inst fn set_worldOrientation(value: crate::UnityEngine::Quaternion);
            inst fn set_worldPosition(value: crate::UnityEngine::Vector3);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+PointerModel+ButtonState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "PointerModel/ButtonState", feature = "UnityEngine+InputSystem+UI+PointerModel+ButtonState")]
    struct PointerModel_ButtonState {
        fields {
            pub m_IsPressed: bool,
            pub m_FramePressState: crate::UnityEngine::EventSystems::PointerEventData_FramePressState,
            pub m_PressTime: f32,
            pub m_PressRaycast: crate::UnityEngine::EventSystems::RaycastResult,
            pub m_PressObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_RawPressObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_LastPressObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_DragObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_PressPosition: crate::UnityEngine::Vector2,
            pub m_ClickTime: f32,
            pub m_ClickCount: i32,
            pub m_Dragging: bool,
            pub m_ClickedOnSameGameObject: bool,
            pub m_IgnoreNextClick: bool,
        }
        methods {
            inst fn CopyPressStateFrom(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn CopyPressStateTo(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnEndFrame();
            inst fn get_clickedOnSameGameObject() -> bool;
            inst fn get_ignoreNextClick() -> bool;
            inst fn get_isPressed() -> bool;
            inst fn get_pressTime() -> f32;
            inst fn get_wasPressedThisFrame() -> bool;
            inst fn get_wasReleasedThisFrame() -> bool;
            inst fn set_clickedOnSameGameObject(value: bool);
            inst fn set_ignoreNextClick(value: bool);
            inst fn set_isPressed(value: bool);
            inst fn set_pressTime(value: f32);
        }
    }
}
