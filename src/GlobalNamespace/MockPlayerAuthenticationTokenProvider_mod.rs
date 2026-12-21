use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerAuthenticationTokenProvider")]
cordl_type! {
    #[il2cpp("", "MockPlayerAuthenticationTokenProvider", feature = "MockPlayerAuthenticationTokenProvider")]
    class MockPlayerAuthenticationTokenProvider: __il::Il2CppObject {
        implements {
            crate::BGNet::Core::IPlatformAccessTokenFetcher,
            crate::GlobalNamespace::IAuthenticationTokenProvider,
        }
        fields {
            pub _userId: __il::Gc<__il::Il2CppString>,
            pub _password: __il::Gc<__il::Il2CppString>,
            pub _hashedUserId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _userName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _platformType_k__BackingField: crate::GlobalNamespace::AuthenticationToken_PlatformType,
            pub _mockTokenData: crate::GlobalNamespace::XPlatformAccessTokenData,
        }
        methods {
            inst fn GetAuthenticationToken() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::AuthenticationToken>>;
            inst fn GetTokenPlatform(tokenPlatformEnvironment: crate::GlobalNamespace::PlatformEnvironment) -> crate::GlobalNamespace::AuthenticationToken_PlatformType;
            inst fn GetXPlatformAccessToken(cancellationToken: crate::System::Threading::CancellationToken, skipCache: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::XPlatformAccessTokenData>>;
            ctor fn New(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>, mockTokenData: crate::GlobalNamespace::XPlatformAccessTokenData);
            inst fn _ctor(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>, mockTokenData: crate::GlobalNamespace::XPlatformAccessTokenData) = ".ctor";
            inst fn get_hashedUserId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_platformType() -> crate::GlobalNamespace::AuthenticationToken_PlatformType;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
