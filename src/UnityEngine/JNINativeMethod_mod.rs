use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+JNINativeMethod")]
cordl_type! {
    #[il2cpp("UnityEngine", "JNINativeMethod", feature = "UnityEngine+JNINativeMethod")]
    struct JNINativeMethod {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub signature: __il::Gc<__il::Il2CppString>,
            pub fnPtr: crate::System::IntPtr,
        }
    }
}
