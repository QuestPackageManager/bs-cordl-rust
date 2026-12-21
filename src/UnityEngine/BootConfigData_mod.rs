use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BootConfigData")]
cordl_type! {
    #[il2cpp("UnityEngine", "BootConfigData", feature = "UnityEngine+BootConfigData")]
    class BootConfigData: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        methods {
            ctor fn New(nativeHandle: crate::System::IntPtr);
            static fn WrapBootConfigData(nativeHandle: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::BootConfigData>;
            inst fn _ctor(nativeHandle: crate::System::IntPtr) = ".ctor";
        }
    }
}
