use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRUIControls+MouseState")]
cordl_type! {
    #[il2cpp("VRUIControls", "MouseState", feature = "VRUIControls+MouseState")]
    class MouseState: __il::Il2CppObject {
        fields {
            pub _trackedButtons: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::VRUIControls::ButtonState>>>,
        }
        methods {
            inst fn AnyPressesThisFrame() -> bool;
            inst fn AnyReleasesThisFrame() -> bool;
            inst fn GetButtonState(button: crate::UnityEngine::EventSystems::PointerEventData_InputButton) -> __il::Gc<crate::VRUIControls::ButtonState>;
            ctor fn New();
            inst fn SetButtonState(button: crate::UnityEngine::EventSystems::PointerEventData_InputButton, stateForMouseButton: crate::UnityEngine::EventSystems::PointerEventData_FramePressState, data: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
