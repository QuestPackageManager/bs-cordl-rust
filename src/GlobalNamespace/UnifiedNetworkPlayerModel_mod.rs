use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnifiedNetworkPlayerModel")]
cordl_type! {
    #[il2cpp("", "UnifiedNetworkPlayerModel", feature = "UnifiedNetworkPlayerModel")]
    class UnifiedNetworkPlayerModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::INetworkPlayerModel,
            crate::GlobalNamespace::IUnifiedNetworkPlayerModel,
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _gameLiftNetworkPlayerModel: __il::Gc<crate::GlobalNamespace::GameLiftNetworkPlayerModel>,
            pub _platformNetworkPlayerModel: __il::Gc<crate::GlobalNamespace::PlatformNetworkPlayerModel>,
            pub _localServerNetworkPlayerModel: __il::Gc<crate::GlobalNamespace::LocalServerNetworkPlayerModel>,
            pub connectedPlayerManagerCreatedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>,
            pub connectedPlayerManagerDestroyedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>,
            pub partySizeChangedEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub partyRefreshingEvent: __il::Gc<crate::System::Action>,
            pub partyChangedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>,
            pub joinRequestedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>,
            pub inviteRequestedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>,
            pub _partyMessageHandler: __il::Gc<crate::GlobalNamespace::PartyMessageHandler>,
            pub _friendPartyMessageHandler: __il::Gc<crate::GlobalNamespace::PartyMessageHandler>,
            pub _activeNetworkPlayerModelType: crate::GlobalNamespace::UnifiedNetworkPlayerModel_ActiveNetworkPlayerModelType,
            pub _localServerPort_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "UnifiedNetworkPlayerModel+ActiveNetworkPlayerModelType")]
            pub ActiveNetworkPlayerModelType = crate::GlobalNamespace::UnifiedNetworkPlayerModel_ActiveNetworkPlayerModelType;
            #[cfg(feature = "UnifiedNetworkPlayerModel+JoinMatchmakingPartyConfig")]
            pub JoinMatchmakingPartyConfig = crate::GlobalNamespace::UnifiedNetworkPlayerModel_JoinMatchmakingPartyConfig;
            #[cfg(feature = "UnifiedNetworkPlayerModel+StartClientPartyConfig")]
            pub StartClientPartyConfig = crate::GlobalNamespace::UnifiedNetworkPlayerModel_StartClientPartyConfig;
        }
        methods {
            inst fn CreatePartyConnection<T>(partyConfig: __il::Gc<crate::GlobalNamespace::INetworkPlayerModelPartyConfig_1<T>>) -> bool;
            inst fn DestroyPartyConnection();
            inst fn Dispose();
            inst fn HandleConnectedPlayerManagerCreated(networkPlayerModel: __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>);
            inst fn HandleConnectedPlayerManagerDestroyed(networkPlayerModel: __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>);
            inst fn HandleFriendConnectToMasterServer(secret: __il::Gc<__il::Il2CppString>);
            inst fn HandleFriendConnected(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandleInviteRequested(player: __il::Gc<crate::GlobalNamespace::INetworkPlayer>);
            inst fn HandleJoinRequested(player: __il::Gc<crate::GlobalNamespace::INetworkPlayer>);
            inst fn HandlePartyChanged(playerModel: __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>);
            inst fn HandlePartyRefreshing();
            inst fn HandlePartySizeChanged(_cordl_size: i32);
            inst fn HandlePlayersChanged();
            inst fn Initialize();
            ctor fn New();
            inst fn RefreshAlternateDiscoveryModels();
            inst fn ResetMasterServerReachability();
            inst fn SetActiveNetworkPlayerModelType(activeNetworkPlayerModelType: crate::GlobalNamespace::UnifiedNetworkPlayerModel_ActiveNetworkPlayerModelType);
            inst fn SetServerFilter(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration);
            inst fn _ctor() = ".ctor";
            inst fn add_connectedPlayerManagerCreatedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            inst fn add_connectedPlayerManagerDestroyedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            inst fn add_inviteRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            inst fn add_joinRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            inst fn add_partyChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            inst fn add_partyRefreshingEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_partySizeChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn get_activeNetworkPlayerModel() -> __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>;
            inst fn get_activeNetworkPlayerModelType() -> crate::GlobalNamespace::UnifiedNetworkPlayerModel_ActiveNetworkPlayerModelType;
            inst fn get_code() -> __il::Gc<__il::Il2CppString>;
            inst fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            inst fn get_connectedPlayerManager() -> __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>;
            inst fn get_currentPartySize() -> i32;
            inst fn get_discoveryEnabled() -> bool;
            inst fn get_enableFriends() -> bool;
            inst fn get_friends() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            inst fn get_hasNetworkingFailed() -> bool;
            inst fn get_localPlayerIsPartyOwner() -> bool;
            inst fn get_localServerPort() -> i32;
            inst fn get_otherPlayers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            inst fn get_partyPlayers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            inst fn get_publicServers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            inst fn get_secret() -> __il::Gc<__il::Il2CppString>;
            inst fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
            inst fn remove_connectedPlayerManagerCreatedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            inst fn remove_connectedPlayerManagerDestroyedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            inst fn remove_inviteRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            inst fn remove_joinRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            inst fn remove_partyChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            inst fn remove_partyRefreshingEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_partySizeChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn set_discoveryEnabled(value: bool);
            inst fn set_enableFriends(value: bool);
            inst fn set_localServerPort(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnifiedNetworkPlayerModel+ActiveNetworkPlayerModelType")]
cordl_type! {
    #[il2cpp("", "UnifiedNetworkPlayerModel/ActiveNetworkPlayerModelType")]
    enum UnifiedNetworkPlayerModel_ActiveNetworkPlayerModelType: i32 {
        GameLift = 0i32,
        LocalServer = 2i32,
        Platform = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnifiedNetworkPlayerModel+JoinMatchmakingPartyConfig")]
cordl_type! {
    #[il2cpp("", "UnifiedNetworkPlayerModel/JoinMatchmakingPartyConfig", feature = "UnifiedNetworkPlayerModel+JoinMatchmakingPartyConfig")]
    class UnifiedNetworkPlayerModel_JoinMatchmakingPartyConfig: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::INetworkPlayerModelPartyConfig_1<__il::Gc<crate::GlobalNamespace::UnifiedNetworkPlayerModel>>,
        }
        fields {
            pub selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub configuration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub secret: __il::Gc<__il::Il2CppString>,
            pub code: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnifiedNetworkPlayerModel+StartClientPartyConfig")]
cordl_type! {
    #[il2cpp("", "UnifiedNetworkPlayerModel/StartClientPartyConfig", feature = "UnifiedNetworkPlayerModel+StartClientPartyConfig")]
    class UnifiedNetworkPlayerModel_StartClientPartyConfig: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::INetworkPlayerModelPartyConfig_1<__il::Gc<crate::GlobalNamespace::UnifiedNetworkPlayerModel>>,
        }
        fields {
            pub selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub configuration: crate::GlobalNamespace::GameplayServerConfiguration,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
