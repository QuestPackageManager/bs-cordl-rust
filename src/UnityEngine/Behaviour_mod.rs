use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Behaviour")]
cordl_type! {
    #[il2cpp("UnityEngine", "Behaviour", feature = "UnityEngine+Behaviour")]
    class Behaviour: crate::UnityEngine::Component, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_enabled() -> bool;
            static fn get_enabled_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isActiveAndEnabled() -> bool;
            static fn get_isActiveAndEnabled_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn set_enabled(value: bool);
            static fn set_enabled_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
