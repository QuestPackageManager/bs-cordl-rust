use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+PointerInputModule")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "PointerInputModule", feature = "UnityEngine+EventSystems+PointerInputModule")]
    class PointerInputModule: crate::UnityEngine::EventSystems::BaseInputModule, contract = PointerInputModule_Methods, marker = UnityObject {
        fields {
            pub m_PointerData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>,
            pub m_MouseState: __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseState>,
        }
        consts {
            kFakeTouchesId: i32 = -4i32;
            kMouseLeftId: i32 = -1i32;
            kMouseMiddleId: i32 = -3i32;
            kMouseRightId: i32 = -2i32;
        }
        types {
            #[cfg(feature = "UnityEngine+EventSystems+PointerInputModule+ButtonState")]
            pub ButtonState = crate::UnityEngine::EventSystems::PointerInputModule_ButtonState;
            #[cfg(feature = "UnityEngine+EventSystems+PointerInputModule+MouseButtonEventData")]
            pub MouseButtonEventData = crate::UnityEngine::EventSystems::PointerInputModule_MouseButtonEventData;
            #[cfg(feature = "UnityEngine+EventSystems+PointerInputModule+MouseState")]
            pub MouseState = crate::UnityEngine::EventSystems::PointerInputModule_MouseState;
        }
        methods {
            inst fn ClearSelection();
            inst fn CopyFromTo(from: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, to: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn DeselectIfSelectionChanged(currentOverGo: __il::Gc<crate::UnityEngine::GameObject>, pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn GetLastPointerEventData(id: i32) -> __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>;
            virtual(29) fn GetMousePointerEventData_0() -> __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseState> = "GetMousePointerEventData";
            virtual(30) fn GetMousePointerEventData_i32_1(id: i32) -> __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseState> = "GetMousePointerEventData";
            inst fn GetPointerData(id: i32, data: __il::ByRefMut<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>, create: bool) -> bool;
            inst fn GetTouchPointerEventData(input: crate::UnityEngine::Touch, pressed: __il::ByRefMut<bool>, released: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>;
            virtual(20) fn IsPointerOverGameObject(pointerId: i32) -> bool;
            ctor fn New();
            virtual(32) fn ProcessDrag(pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(31) fn ProcessMove(pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn RemovePointerData(data: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            static fn ShouldStartDrag(pressPos: crate::UnityEngine::Vector2, currentPos: crate::UnityEngine::Vector2, threshold: f32, useDragThreshold: bool) -> bool;
            inst fn StateForMouseButton(buttonId: i32) -> crate::UnityEngine::EventSystems::PointerEventData_FramePressState;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+PointerInputModule+ButtonState")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "PointerInputModule/ButtonState", feature = "UnityEngine+EventSystems+PointerInputModule+ButtonState")]
    class PointerInputModule_ButtonState: __il::Il2CppObject {
        fields {
            pub m_Button: crate::UnityEngine::EventSystems::PointerEventData_InputButton,
            pub m_EventData: __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseButtonEventData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_button() -> crate::UnityEngine::EventSystems::PointerEventData_InputButton;
            inst fn get_eventData() -> __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseButtonEventData>;
            inst fn set_button(value: crate::UnityEngine::EventSystems::PointerEventData_InputButton);
            inst fn set_eventData(value: __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseButtonEventData>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+PointerInputModule+MouseButtonEventData")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "PointerInputModule/MouseButtonEventData", feature = "UnityEngine+EventSystems+PointerInputModule+MouseButtonEventData")]
    class PointerInputModule_MouseButtonEventData: __il::Il2CppObject {
        fields {
            pub buttonState: crate::UnityEngine::EventSystems::PointerEventData_FramePressState,
            pub buttonData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>,
        }
        methods {
            ctor fn New();
            inst fn PressedThisFrame() -> bool;
            inst fn ReleasedThisFrame() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+PointerInputModule+MouseState")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "PointerInputModule/MouseState", feature = "UnityEngine+EventSystems+PointerInputModule+MouseState")]
    class PointerInputModule_MouseState: __il::Il2CppObject {
        fields {
            pub m_TrackedButtons: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_ButtonState>>>,
        }
        methods {
            inst fn AnyPressesThisFrame() -> bool;
            inst fn AnyReleasesThisFrame() -> bool;
            inst fn GetButtonState(button: crate::UnityEngine::EventSystems::PointerEventData_InputButton) -> __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_ButtonState>;
            ctor fn New();
            inst fn SetButtonState(button: crate::UnityEngine::EventSystems::PointerEventData_InputButton, stateForMouseButton: crate::UnityEngine::EventSystems::PointerEventData_FramePressState, data: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
