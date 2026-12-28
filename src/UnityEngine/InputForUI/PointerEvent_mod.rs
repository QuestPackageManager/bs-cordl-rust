use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+PointerEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "PointerEvent", feature = "UnityEngine+InputForUI+PointerEvent")]
    struct PointerEvent {
        implements {
            crate::UnityEngine::InputForUI::IEventProperties,
        }
        fields {
            pub _cordl_type: crate::UnityEngine::InputForUI::PointerEvent_Type,
            pub pointerIndex: i32,
            pub position: crate::UnityEngine::Vector2,
            pub deltaPosition: crate::UnityEngine::Vector2,
            pub worldPosition: crate::UnityEngine::Vector3,
            pub worldOrientation: crate::UnityEngine::Quaternion,
            pub maxDistance: f32,
            pub scroll: crate::UnityEngine::Vector2,
            pub displayIndex: i32,
            pub tilt: crate::UnityEngine::Vector2,
            pub twist: f32,
            pub pressure: f32,
            pub isInverted: bool,
            pub button: crate::UnityEngine::InputForUI::PointerEvent_Button,
            pub buttonsState: crate::UnityEngine::InputForUI::PointerEvent_ButtonsState,
            pub clickCount: i32,
            pub _timestamp_k__BackingField: crate::Unity::IntegerTime::DiscreteTime,
            pub _eventSource_k__BackingField: crate::UnityEngine::InputForUI::EventSource,
            pub _playerId_k__BackingField: u32,
            pub _eventModifiers_k__BackingField: crate::UnityEngine::InputForUI::EventModifiers,
        }
        types {
            #[cfg(feature = "UnityEngine+InputForUI+PointerEvent+Button")]
            pub Button = crate::UnityEngine::InputForUI::PointerEvent_Button;
            #[cfg(feature = "UnityEngine+InputForUI+PointerEvent+ButtonsState")]
            pub ButtonsState = crate::UnityEngine::InputForUI::PointerEvent_ButtonsState;
            #[cfg(feature = "UnityEngine+InputForUI+PointerEvent+Type")]
            pub Type = crate::UnityEngine::InputForUI::PointerEvent_Type;
        }
        methods {
            static fn ButtonFromButtonIndex(index: i32) -> crate::UnityEngine::InputForUI::PointerEvent_Button;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_altitude() -> f32;
            inst fn get_azimuth() -> f32;
            inst fn get_eventModifiers() -> crate::UnityEngine::InputForUI::EventModifiers;
            inst fn get_eventSource() -> crate::UnityEngine::InputForUI::EventSource;
            inst fn get_isPrimaryPointer() -> bool;
            inst fn get_timestamp() -> crate::Unity::IntegerTime::DiscreteTime;
            inst fn get_worldRay() -> crate::UnityEngine::Ray;
            inst fn set_eventModifiers(value: crate::UnityEngine::InputForUI::EventModifiers);
            inst fn set_eventSource(value: crate::UnityEngine::InputForUI::EventSource);
            inst fn set_playerId(value: u32);
            inst fn set_timestamp(value: crate::Unity::IntegerTime::DiscreteTime);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+PointerEvent+Button")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "PointerEvent/Button")]
    enum PointerEvent_Button: u32 {
        None = 0u32,
        FingerInTouch = 1u32,
        MouseRight = 2u32,
        MouseMiddle = 4u32,
        MouseForward = 8u32,
        MouseBack = 16u32,
        ;
        MouseLeft = FingerInTouch,
        PenTipInTouch = FingerInTouch,
        Primary = FingerInTouch,
        PenEraserInTouch = MouseRight,
        PenBarrelButton = MouseMiddle,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+PointerEvent+ButtonsState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "PointerEvent/ButtonsState", feature = "UnityEngine+InputForUI+PointerEvent+ButtonsState")]
    struct PointerEvent_ButtonsState {
        fields {
            pub _state: u32,
        }
        methods {
            inst fn Get(button: crate::UnityEngine::InputForUI::PointerEvent_Button) -> bool;
            inst fn Reset();
            inst fn Set(button: crate::UnityEngine::InputForUI::PointerEvent_Button, pressed: bool);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+PointerEvent+Type")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "PointerEvent/Type")]
    enum PointerEvent_Type: i32 {
        PointerMoved = 1i32,
        Scroll = 2i32,
        ButtonPressed = 3i32,
        ButtonReleased = 4i32,
        State = 5i32,
        TouchCanceled = 6i32,
        ;
        TrackedCanceled = TouchCanceled,
    }
}
