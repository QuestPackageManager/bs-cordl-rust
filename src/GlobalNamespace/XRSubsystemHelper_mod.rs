use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_XRSubsystemHelper")]
cordl_type! {
    #[il2cpp("", "XRSubsystemHelper", feature = "XRSubsystemHelper")]
    class XRSubsystemHelper: __il::Il2CppObject {
        methods {
            static fn GetCurrentDisplaySubsystem() -> __il::Gc<__il::Il2CppObject>;
            static fn GetCurrentDisplaySubsystemDescriptor() -> __il::Gc<crate::UnityEngine::XR::XRDisplaySubsystemDescriptor>;
            static fn GetCurrentInputSubsystem() -> __il::Gc<crate::UnityEngine::XR::XRInputSubsystem>;
        }
    }
}
