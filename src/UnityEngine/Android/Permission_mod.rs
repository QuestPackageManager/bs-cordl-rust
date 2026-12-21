use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+Permission")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "Permission", feature = "UnityEngine+Android+Permission")]
    struct Permission, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn GetUnityPermissions() -> __il::Gc<crate::UnityEngine::AndroidJavaObject>;
            static fn HasUserAuthorizedPermission(permission: __il::Gc<__il::Il2CppString>) -> bool;
            static fn RequestUserPermission(permission: __il::Gc<__il::Il2CppString>, callbacks: __il::Gc<crate::UnityEngine::Android::PermissionCallbacks>);
            static fn RequestUserPermissions(permissions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, callbacks: __il::Gc<crate::UnityEngine::Android::PermissionCallbacks>);
        }
    }
}
