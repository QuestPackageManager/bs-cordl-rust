use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IAuthenticationTokenProvider")]
cordl_type! {
    #[il2cpp("", "IAuthenticationTokenProvider", feature = "IAuthenticationTokenProvider")]
    interface IAuthenticationTokenProvider {
        implements {
            crate::BGNet::Core::IPlatformAccessTokenFetcher,
        }
        methods {
            virtual(0) fn GetAuthenticationToken() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::AuthenticationToken>>;
            virtual(1) fn GetTokenPlatform(tokenPlatformEnvironment: crate::GlobalNamespace::PlatformEnvironment) -> crate::GlobalNamespace::AuthenticationToken_PlatformType;
            virtual(2) fn get_hashedUserId() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn get_platformType() -> crate::GlobalNamespace::AuthenticationToken_PlatformType;
            virtual(3) fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
