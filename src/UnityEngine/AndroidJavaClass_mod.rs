use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AndroidJavaClass")]
cordl_type! {
    #[il2cpp("UnityEngine", "AndroidJavaClass", feature = "UnityEngine+AndroidJavaClass")]
    class AndroidJavaClass: crate::UnityEngine::AndroidJavaObject {
        methods {
            ctor fn New_Il2CppString0(className: __il::Gc<__il::Il2CppString>);
            ctor fn New_IntPtr1(jclass: crate::System::IntPtr);
            inst fn _AndroidJavaClass(className: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppString0(className: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_IntPtr1(jclass: crate::System::IntPtr) = ".ctor";
        }
    }
}
