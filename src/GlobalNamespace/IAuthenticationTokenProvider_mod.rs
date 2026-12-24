use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IAuthenticationTokenProvider")]
cordl_type! {
    #[il2cpp("", "IAuthenticationTokenProvider", feature = "IAuthenticationTokenProvider")]
    interface IAuthenticationTokenProvider, contract = IAuthenticationTokenProvider_Methods {
        implements {
            crate::BGNet::Core::IPlatformAccessTokenFetcher,
        }
        methods {
            virtual(0) fn GetTokenPlatform(tokenPlatformEnvironment: crate::GlobalNamespace::PlatformEnvironment) -> crate::GlobalNamespace::AuthenticationToken_PlatformType;
            virtual(1) fn get_hashedUserId() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn get_platformType() -> crate::GlobalNamespace::AuthenticationToken_PlatformType;
            virtual(2) fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
