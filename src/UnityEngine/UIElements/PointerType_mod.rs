use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerType", feature = "UnityEngine+UIElements+PointerType")]
    class PointerType: __il::Il2CppObject {
        methods {
            static fn GetPointerType(pointerId: i32) -> __il::Gc<__il::Il2CppString>;
            static fn IsDirectManipulationDevice(pointerType: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
