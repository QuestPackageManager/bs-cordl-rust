use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_XPlatformAccessTokenData")]
cordl_type! {
    #[il2cpp("", "XPlatformAccessTokenData", feature = "XPlatformAccessTokenData")]
    struct XPlatformAccessTokenData {
        fields {
            pub token: __il::Gc<__il::Il2CppString>,
            pub platformEnvironment: crate::GlobalNamespace::PlatformEnvironment,
        }
        consts {
            kMinimalTokenLength: i32 = 64i32;
        }
        methods {
            inst fn IsValid() -> bool;
            inst fn _ctor(token: __il::Gc<__il::Il2CppString>, platformEnvironment: crate::GlobalNamespace::PlatformEnvironment) = ".ctor";
        }
    }
}
