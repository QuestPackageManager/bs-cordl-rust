use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AuthenticationTokenPlatformExtensions")]
cordl_type! {
    #[il2cpp("", "AuthenticationTokenPlatformExtensions", feature = "AuthenticationTokenPlatformExtensions")]
    class AuthenticationTokenPlatformExtensions: __il::Il2CppObject {
        methods {
            static fn ToAuthenticationTokenPlatform(platform: crate::GlobalNamespace::UserInfo_Platform) -> crate::GlobalNamespace::AuthenticationToken_PlatformType;
        }
    }
}
