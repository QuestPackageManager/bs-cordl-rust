use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+GameLift+GetMultiplayerInstanceRequest")]
cordl_type! {
    #[il2cpp("BGNet.Core.GameLift", "GetMultiplayerInstanceRequest", feature = "BGNet+Core+GameLift+GetMultiplayerInstanceRequest")]
    struct GetMultiplayerInstanceRequest {
        fields {
            pub version: __il::Gc<__il::Il2CppString>,
            pub serviceEnvironment: crate::GlobalNamespace::ServiceEnvironment,
            pub singleUseAuthToken: __il::Gc<__il::Il2CppString>,
            pub beatmapLevelSelectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub gameplayServerConfiguration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub userId: __il::Gc<__il::Il2CppString>,
            pub privateGameSecret: __il::Gc<__il::Il2CppString>,
            pub privateGameCode: __il::Gc<__il::Il2CppString>,
            pub platform: crate::GlobalNamespace::AuthenticationToken_PlatformType,
            pub authUserId: __il::Gc<__il::Il2CppString>,
            pub gameliftRegionLatencies: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i64>>,
            pub ticketId: __il::Gc<__il::Il2CppString>,
            pub placementId: __il::Gc<__il::Il2CppString>,
            pub customLocation: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(version: __il::Gc<__il::Il2CppString>, serviceEnvironment: crate::GlobalNamespace::ServiceEnvironment, userId: __il::Gc<__il::Il2CppString>, beatmapLevelSelectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, gameplayServerConfiguration: crate::GlobalNamespace::GameplayServerConfiguration, platform: crate::GlobalNamespace::AuthenticationToken_PlatformType, authUserId: __il::Gc<__il::Il2CppString>, singleUseAuthToken: __il::Gc<__il::Il2CppString>, privateGameSecret: __il::Gc<__il::Il2CppString>, privateGameCode: __il::Gc<__il::Il2CppString>, gameliftRegionLatencies: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i64>>, ticketId: __il::Gc<__il::Il2CppString>, placementId: __il::Gc<__il::Il2CppString>, customLocation: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
