use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+GameLift+PlayerSessionInfo")]
cordl_type! {
    #[il2cpp("BGNet.Core.GameLift", "PlayerSessionInfo", feature = "BGNet+Core+GameLift+PlayerSessionInfo")]
    class PlayerSessionInfo: __il::Il2CppObject {
        fields {
            pub playerSessionId: __il::Gc<__il::Il2CppString>,
            pub gameSessionId: __il::Gc<__il::Il2CppString>,
            pub dnsName: __il::Gc<__il::Il2CppString>,
            pub ipAddress: __il::Gc<__il::Il2CppString>,
            pub port: i32,
            pub beatmapLevelSelectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub gameplayServerConfiguration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub privateGameSecret: __il::Gc<__il::Il2CppString>,
            pub privateGameCode: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
