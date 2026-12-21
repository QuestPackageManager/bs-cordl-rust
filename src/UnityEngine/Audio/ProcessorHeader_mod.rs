use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorHeader")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorHeader", feature = "UnityEngine+Audio+ProcessorHeader")]
    struct ProcessorHeader {
        fields {
            pub m_Control: __il::Gc<__il::Il2CppObject>,
            pub DualThreadHandle: crate::Unity::Audio::Handle,
            pub NativeProcessorFunction: crate::System::IntPtr,
            pub NativeControlFunction: crate::System::IntPtr,
            pub ProcessorReflectionData: crate::System::IntPtr,
            pub ControlReflectionData: crate::System::IntPtr,
        }
        methods {
            inst fn InvokeProcessor(_cordl_fn: crate::UnityEngine::Audio::ProcessorFunction, args: __il::Gc<__il::Il2CppObject>);
            inst fn IsSameControl(other: __il::Gc<__il::Il2CppObject>) -> bool;
        }
    }
}
