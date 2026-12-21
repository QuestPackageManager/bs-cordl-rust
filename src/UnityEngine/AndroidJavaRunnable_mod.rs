use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AndroidJavaRunnable")]
cordl_type! {
    #[il2cpp("UnityEngine", "AndroidJavaRunnable", feature = "UnityEngine+AndroidJavaRunnable")]
    class AndroidJavaRunnable: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
