use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+PermissionCallbacks")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "PermissionCallbacks", feature = "UnityEngine+Android+PermissionCallbacks")]
    class PermissionCallbacks: crate::UnityEngine::AndroidJavaProxy {
        fields {
            pub PermissionGranted: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub PermissionDenied: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub PermissionDeniedAndDontAskAgain: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub PermissionRequestDismissed: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Android+PermissionCallbacks+Result")]
            pub Result = crate::UnityEngine::Android::PermissionCallbacks_Result;
        }
        methods {
            virtual(6) fn Invoke(methodName: __il::Gc<__il::Il2CppString>, javaArgs: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_PermissionDenied(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_PermissionDeniedAndDontAskAgain(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_PermissionGranted(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_PermissionRequestDismissed(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn onPermissionResult(javaArgs: crate::System::IntPtr);
            inst fn remove_PermissionDenied(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_PermissionDeniedAndDontAskAgain(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_PermissionGranted(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_PermissionRequestDismissed(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Android+PermissionCallbacks+Result")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "PermissionCallbacks/Result")]
    enum PermissionCallbacks_Result: i32 {
        Denied = 2i32,
        DeniedDontAskAgain = 3i32,
        Dismissed = 0i32,
        Granted = 1i32,
    }
}
