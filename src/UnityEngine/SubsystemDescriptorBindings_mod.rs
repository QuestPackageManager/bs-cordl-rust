use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SubsystemDescriptorBindings")]
cordl_type! {
    #[il2cpp("UnityEngine", "SubsystemDescriptorBindings", feature = "UnityEngine+SubsystemDescriptorBindings")]
    class SubsystemDescriptorBindings: __il::Il2CppObject {
        methods {
            static fn Create(descriptorPtr: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn GetId(descriptorPtr: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString>;
            static fn GetId_Injected(descriptorPtr: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
        }
    }
}
