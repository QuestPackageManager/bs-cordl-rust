use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+Unmarshal")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "Unmarshal", feature = "UnityEngine+Bindings+Unmarshal")]
    struct Unmarshal, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn FromIntPtrUnsafe(gcHandle: crate::System::IntPtr) -> crate::System::Runtime::InteropServices::GCHandle;
            static fn UnmarshalUnityObject<T>(gcHandlePtr: crate::System::IntPtr) -> T;
        }
    }
}
