use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+StandaloneInputModule")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "StandaloneInputModule", feature = "UnityEngine+EventSystems+StandaloneInputModule")]
    class StandaloneInputModule: crate::UnityEngine::EventSystems::PointerInputModule, marker = UnityObject {
        fields {
            pub m_PrevActionTime: f32,
            pub m_LastMoveVector: crate::UnityEngine::Vector2,
            pub m_ConsecutiveMoveCount: i32,
            pub m_LastMousePosition: crate::UnityEngine::Vector2,
            pub m_MousePosition: crate::UnityEngine::Vector2,
            pub m_CurrentFocusedGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_InputPointerEvents: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>,
            pub m_HorizontalAxis: __il::Gc<__il::Il2CppString>,
            pub m_VerticalAxis: __il::Gc<__il::Il2CppString>,
            pub m_SubmitButton: __il::Gc<__il::Il2CppString>,
            pub m_CancelButton: __il::Gc<__il::Il2CppString>,
            pub m_InputActionsPerSecond: f32,
            pub m_RepeatDelay: f32,
            pub m_ForceModuleActive: bool,
        }
        consts {
            doubleClickTime: f32 = 0.3f32;
        }
        types {
            #[cfg(feature = "UnityEngine+EventSystems+StandaloneInputModule+InputMode")]
            pub InputMode = crate::UnityEngine::EventSystems::StandaloneInputModule_InputMode;
        }
        methods {
            virtual(23) fn ActivateModule();
            virtual(22) fn DeactivateModule();
            virtual(33) fn ForceAutoSelect() -> bool;
            inst fn GetCurrentFocusedGameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn GetRawMoveVector() -> crate::UnityEngine::Vector2;
            ctor fn New();
            virtual(17) fn Process();
            inst fn ProcessMouseEvent_0() = "ProcessMouseEvent";
            inst fn ProcessMouseEvent_i32_1(id: i32) = "ProcessMouseEvent";
            inst fn ProcessMousePress(data: __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseButtonEventData>);
            inst fn ProcessTouchEvents() -> bool;
            inst fn ProcessTouchPress(pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, pressed: bool, released: bool);
            inst fn ReleaseMouse(pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, currentOverGo: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn ReleasePointerDrags();
            inst fn SendMoveEventToSelectedObject() -> bool;
            inst fn SendSubmitEventToSelectedObject() -> bool;
            inst fn SendUpdateEventToSelectedObject() -> bool;
            virtual(21) fn ShouldActivateModule() -> bool;
            inst fn ShouldIgnoreEventsOnNoFocus() -> bool;
            virtual(24) fn UpdateModule();
            inst fn _ctor() = ".ctor";
            inst fn get_allowActivationOnMobileDevice() -> bool;
            inst fn get_cancelButton() -> __il::Gc<__il::Il2CppString>;
            inst fn get_forceModuleActive() -> bool;
            inst fn get_horizontalAxis() -> __il::Gc<__il::Il2CppString>;
            inst fn get_inputActionsPerSecond() -> f32;
            inst fn get_inputMode() -> crate::UnityEngine::EventSystems::StandaloneInputModule_InputMode;
            inst fn get_repeatDelay() -> f32;
            inst fn get_submitButton() -> __il::Gc<__il::Il2CppString>;
            inst fn get_verticalAxis() -> __il::Gc<__il::Il2CppString>;
            inst fn set_allowActivationOnMobileDevice(value: bool);
            inst fn set_cancelButton(value: __il::Gc<__il::Il2CppString>);
            inst fn set_forceModuleActive(value: bool);
            inst fn set_horizontalAxis(value: __il::Gc<__il::Il2CppString>);
            inst fn set_inputActionsPerSecond(value: f32);
            inst fn set_repeatDelay(value: f32);
            inst fn set_submitButton(value: __il::Gc<__il::Il2CppString>);
            inst fn set_verticalAxis(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+StandaloneInputModule+InputMode")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "StandaloneInputModule/InputMode")]
    enum StandaloneInputModule_InputMode: i32 {
        Buttons = 1i32,
        Mouse = 0i32,
    }
}
