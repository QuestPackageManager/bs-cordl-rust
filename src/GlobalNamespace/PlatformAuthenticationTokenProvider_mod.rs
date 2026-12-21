use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformAuthenticationTokenProvider")]
cordl_type! {
    #[il2cpp("", "PlatformAuthenticationTokenProvider", feature = "PlatformAuthenticationTokenProvider")]
    class PlatformAuthenticationTokenProvider: __il::Il2CppObject {
        implements {
            crate::BGNet::Core::IPlatformAccessTokenFetcher,
            crate::GlobalNamespace::IAuthenticationTokenProvider,
        }
        fields {
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _userId: __il::Gc<__il::Il2CppString>,
            pub _userName: __il::Gc<__il::Il2CppString>,
            pub _hashedUserId: __il::Gc<__il::Il2CppString>,
            pub _platformType: crate::GlobalNamespace::AuthenticationToken_PlatformType,
        }
        methods {
            inst fn GetAuthenticationToken() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::AuthenticationToken>>;
            inst fn GetTokenPlatform(tokenPlatformEnvironment: crate::GlobalNamespace::PlatformEnvironment) -> crate::GlobalNamespace::AuthenticationToken_PlatformType;
            inst fn GetXPlatformAccessToken(cancellationToken: crate::System::Threading::CancellationToken, skipCacheRead: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::XPlatformAccessTokenData>>;
            ctor fn New(platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>, userInfo: __il::Gc<crate::GlobalNamespace::UserInfo>);
            inst fn _ctor(platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>, userInfo: __il::Gc<crate::GlobalNamespace::UserInfo>) = ".ctor";
            inst fn get_hashedUserId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_platformType() -> crate::GlobalNamespace::AuthenticationToken_PlatformType;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
