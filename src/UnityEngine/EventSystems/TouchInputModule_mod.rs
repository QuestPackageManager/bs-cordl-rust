use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+TouchInputModule")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "TouchInputModule", feature = "UnityEngine+EventSystems+TouchInputModule")]
    class TouchInputModule: crate::UnityEngine::EventSystems::PointerInputModule, marker = UnityObject {
        fields {
            pub m_LastMousePosition: crate::UnityEngine::Vector2,
            pub m_MousePosition: crate::UnityEngine::Vector2,
            pub m_InputPointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>,
            pub m_ForceModuleActive: bool,
        }
        methods {
            virtual(22) fn DeactivateModule();
            inst fn FakeTouches();
            virtual(25) fn IsModuleSupported() -> bool;
            ctor fn New();
            virtual(17) fn Process();
            inst fn ProcessTouchEvents();
            inst fn ProcessTouchPress(pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, pressed: bool, released: bool);
            virtual(21) fn ShouldActivateModule() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(24) fn UpdateModule();
            inst fn UseFakeInput() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_allowActivationOnStandalone() -> bool;
            inst fn get_forceModuleActive() -> bool;
            inst fn set_allowActivationOnStandalone(value: bool);
            inst fn set_forceModuleActive(value: bool);
        }
    }
}
