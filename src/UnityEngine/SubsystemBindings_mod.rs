use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SubsystemBindings")]
cordl_type! {
    #[il2cpp("UnityEngine", "SubsystemBindings", feature = "UnityEngine+SubsystemBindings")]
    class SubsystemBindings: __il::Il2CppObject {
        methods {
            static fn DestroySubsystem(nativePtr: crate::System::IntPtr);
        }
    }
}
