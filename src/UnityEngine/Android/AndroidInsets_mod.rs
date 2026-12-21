use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidInsets")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidInsets", feature = "UnityEngine+Android+AndroidInsets")]
    class AndroidInsets: __il::Il2CppObject {
        fields {
            pub m_NativeHandle: crate::System::IntPtr,
        }
        methods {
            inst fn SetNativeHandle(ptr: crate::System::IntPtr);
        }
    }
}
