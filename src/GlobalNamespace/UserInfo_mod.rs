use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UserInfo")]
cordl_type! {
    #[il2cpp("", "UserInfo", feature = "UserInfo")]
    class UserInfo: __il::Il2CppObject {
        fields {
            pub platform: crate::GlobalNamespace::UserInfo_Platform,
            pub platformUserId: __il::Gc<__il::Il2CppString>,
            pub userName: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UserInfo+Platform")]
            pub Platform = crate::GlobalNamespace::UserInfo_Platform;
        }
        methods {
            ctor fn New(platform: crate::GlobalNamespace::UserInfo_Platform, platformUserId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(platform: crate::GlobalNamespace::UserInfo_Platform, platformUserId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UserInfo+Platform")]
cordl_type! {
    #[il2cpp("", "UserInfo/Platform")]
    enum UserInfo_Platform: i32 {
        Oculus = 2i32,
        PS4 = 3i32,
        PS5 = 4i32,
        Steam = 1i32,
        Test = 0i32,
    }
}
