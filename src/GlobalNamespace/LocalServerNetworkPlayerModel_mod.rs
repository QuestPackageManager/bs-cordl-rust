use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalServerNetworkPlayerModel")]
cordl_type! {
    #[il2cpp("", "LocalServerNetworkPlayerModel", feature = "LocalServerNetworkPlayerModel")]
    class LocalServerNetworkPlayerModel: crate::GlobalNamespace::NetworkPlayerModel_1<__il::Gc<crate::GlobalNamespace::LocalServerConnectionManager>>, marker = UnityObject {
        fields {
            pub _cachedConnectToServerParams: __il::Gc<crate::GlobalNamespace::LocalServerConnectionManager_LocalServerConnectionManagerConnectToServerParams>,
            pub _cachedStartClientParams: __il::Gc<crate::GlobalNamespace::LocalServerConnectionManager_LocalServerConnectionManagerStartClientParams>,
            pub _localPort: i32,
        }
        types {
            #[cfg(feature = "LocalServerNetworkPlayerModel+LocalServerJoinMatchmakingPartyConfig")]
            pub LocalServerJoinMatchmakingPartyConfig = crate::GlobalNamespace::LocalServerNetworkPlayerModel_LocalServerJoinMatchmakingPartyConfig;
        }
        methods {
            virtual(62) fn CreatePartyConnection<T2>(config: __il::Gc<crate::GlobalNamespace::INetworkPlayerModelPartyConfig_1<T2>>) -> bool;
            virtual(67) fn GetConnectToServerParams(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration, secret: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<__il::Gc<crate::GlobalNamespace::LocalServerConnectionManager>>>;
            virtual(68) fn GetStartClientParams(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration) -> __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<__il::Gc<crate::GlobalNamespace::LocalServerConnectionManager>>>;
            ctor fn New();
            virtual(69) fn RefreshPublicServers(localSelectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, localConfiguration: crate::GlobalNamespace::GameplayServerConfiguration, onSuccess: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::PublicServerInfo>>>>, onFailure: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn _ctor() = ".ctor";
            virtual(65) fn get_code() -> __il::Gc<__il::Il2CppString>;
            virtual(40) fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            virtual(66) fn get_partyOwnerId() -> __il::Gc<__il::Il2CppString>;
            virtual(64) fn get_secret() -> __il::Gc<__il::Il2CppString>;
            virtual(41) fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
        }
    }
}
#[cfg(feature = "cordl_class_LocalServerNetworkPlayerModel+LocalServerJoinMatchmakingPartyConfig")]
cordl_type! {
    #[il2cpp("", "LocalServerNetworkPlayerModel/LocalServerJoinMatchmakingPartyConfig", feature = "LocalServerNetworkPlayerModel+LocalServerJoinMatchmakingPartyConfig")]
    class LocalServerNetworkPlayerModel_LocalServerJoinMatchmakingPartyConfig: crate::GlobalNamespace::NetworkPlayerModel_1_JoinMatchmakingPartyConfig<__il::Gc<crate::GlobalNamespace::LocalServerConnectionManager>> {
        fields {
            pub localPort: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
