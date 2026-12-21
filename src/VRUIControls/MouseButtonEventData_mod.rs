use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRUIControls+MouseButtonEventData")]
cordl_type! {
    #[il2cpp("VRUIControls", "MouseButtonEventData", feature = "VRUIControls+MouseButtonEventData")]
    class MouseButtonEventData: __il::Il2CppObject {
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
