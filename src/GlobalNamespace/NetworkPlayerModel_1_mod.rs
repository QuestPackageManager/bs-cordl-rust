use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkPlayerModel_1")]
cordl_type! {
    #[il2cpp("", "NetworkPlayerModel`1", feature = "NetworkPlayerModel_1")]
    class NetworkPlayerModel_1<T>: crate::GlobalNamespace::BaseNetworkPlayerModel, contract = NetworkPlayerModel_1_Methods, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INetworkPlayerModel,
        }
        fields {
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _authenticationTokenProviderTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>>>,
            pub _localPlayer: __il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1_NetworkPlayer<T>>,
            pub _networkingFailed: bool,
            pub _masterServerUnreachable: bool,
            pub _currentPlayerCount: i32,
            pub partySizeChangedEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub partyRefreshingEvent: __il::Gc<crate::System::Action>,
            pub partyChangedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>,
            pub joinRequestedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>,
            pub inviteRequestedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>,
            pub _partyPlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1_NetworkPlayer<T>>>>,
            pub _publicServers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1_NetworkServer<T>>>>,
            pub _lastServerRefresh: f32,
            pub _isRefreshing: bool,
            pub _filterChanged: bool,
        }
        consts {
            kMockedPlatformKey: &'static str = "mock";
            kOculusMockedPlatformKey: &'static str = "oculus-mock";
            kOculusPlatformKey: &'static str = "oculus";
            kServerRefreshFrequency: f32 = 10f32;
            kServerTimeoutPeriod: f32 = 21f32;
            kSteamPlatformKey: &'static str = "steam";
        }
        types {
            #[cfg(feature = "NetworkPlayerModel_1+JoinMatchmakingPartyConfig")]
            pub JoinMatchmakingPartyConfig = crate::GlobalNamespace::NetworkPlayerModel_1_JoinMatchmakingPartyConfig<T>;
            #[cfg(feature = "NetworkPlayerModel_1+NetworkPlayer")]
            pub NetworkPlayer = crate::GlobalNamespace::NetworkPlayerModel_1_NetworkPlayer<T>;
            #[cfg(feature = "NetworkPlayerModel_1+NetworkServer")]
            pub NetworkServer = crate::GlobalNamespace::NetworkPlayerModel_1_NetworkServer<T>;
            #[cfg(feature = "NetworkPlayerModel_1+StartClientPartyConfig")]
            pub StartClientPartyConfig = crate::GlobalNamespace::NetworkPlayerModel_1_StartClientPartyConfig<T>;
        }
        methods {
            virtual(60) fn Connected();
            virtual(53) fn ConnectionFailed(reason: crate::GlobalNamespace::ConnectionFailedReason);
            virtual(62) fn CreatePartyConnection<T2>(config: __il::Gc<crate::GlobalNamespace::INetworkPlayerModelPartyConfig_1<T2>>) -> bool;
            virtual(61) fn Disconnected(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            abstract(67) fn GetConnectToServerParams(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration, secret: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<T>>;
            virtual(52) fn GetOtherPlayers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            virtual(51) fn GetPartyPlayers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            inst fn GetPlayer(userId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1_NetworkPlayer<T>>;
            inst fn GetServer(code: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1_NetworkServer<T>>;
            abstract(68) fn GetStartClientParams(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration) -> __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<T>>;
            inst fn HandleInviteRequested(player: __il::Gc<crate::GlobalNamespace::INetworkPlayer>);
            inst fn HandleJoinRequested(player: __il::Gc<crate::GlobalNamespace::INetworkPlayer>);
            inst fn HandlePartyChanged(playerModel: __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>);
            inst fn HandlePlayersChanged();
            inst fn InitAuthenticationTokenProvider() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>>>;
            ctor fn New();
            virtual(54) fn PlayerConnected(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            virtual(55) fn PlayerDisconnected(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            virtual(58) fn PlayerOrderChanged(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            virtual(56) fn PlayerStateChanged(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn Refresh();
            abstract(69) fn RefreshPublicServers(localSelectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, localConfiguration: crate::GlobalNamespace::GameplayServerConfiguration, onSuccess: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::PublicServerInfo>>>>, onFailure: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn ResetMasterServerReachability();
            virtual(8) fn Start();
            virtual(9) fn Update();
            inst fn _ctor() = ".ctor";
            virtual(48) fn add_inviteRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(46) fn add_joinRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(42) fn add_partyChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            inst fn add_partyRefreshingEvent(value: __il::Gc<crate::System::Action>);
            virtual(44) fn add_partySizeChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn get_authenticationTokenProviderTask() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>>>;
            abstract(65) fn get_code() -> __il::Gc<__il::Il2CppString>;
            inst fn get_connectionManager() -> T;
            virtual(39) fn get_currentPartySize() -> i32;
            virtual(38) fn get_hasNetworkingFailed() -> bool;
            virtual(50) fn get_localPlayerIsPartyOwner() -> bool;
            abstract(66) fn get_partyOwnerId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_publicServers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            abstract(64) fn get_secret() -> __il::Gc<__il::Il2CppString>;
            virtual(49) fn remove_inviteRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(47) fn remove_joinRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(43) fn remove_partyChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            inst fn remove_partyRefreshingEvent(value: __il::Gc<crate::System::Action>);
            virtual(45) fn remove_partySizeChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
#[cfg(feature = "cordl_class_NetworkPlayerModel_1+JoinMatchmakingPartyConfig")]
cordl_type! {
    #[il2cpp("", "NetworkPlayerModel`1/JoinMatchmakingPartyConfig", feature = "NetworkPlayerModel_1+JoinMatchmakingPartyConfig")]
    class NetworkPlayerModel_1_JoinMatchmakingPartyConfig<T>: crate::GlobalNamespace::BaseNetworkPlayerModel_PartyConfig {
        implements {
            crate::GlobalNamespace::INetworkPlayerModelPartyConfig_1<__il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1<T>>>,
        }
        fields {
            pub secret: __il::Gc<__il::Il2CppString>,
            pub code: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_NetworkPlayerModel_1+NetworkPlayer")]
cordl_type! {
    #[il2cpp("", "NetworkPlayerModel`1/NetworkPlayer", feature = "NetworkPlayerModel_1+NetworkPlayer")]
    class NetworkPlayerModel_1_NetworkPlayer<T>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::INetworkPlayer,
        }
        fields {
            pub _playerModel: __il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1<T>>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        }
        methods {
            inst fn Block();
            inst fn Invite();
            inst fn Join_0() = "Join";
            inst fn Join_Il2CppString1(password: __il::Gc<__il::Il2CppString>) = "Join";
            inst fn Kick();
            inst fn Leave();
            ctor fn New(playerModel: __il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1<T>>, connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn SendInviteResponse(accept: bool);
            inst fn SendJoinResponse(accept: bool);
            inst fn Unblock();
            inst fn _ctor(playerModel: __il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1<T>>, connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>) = ".ctor";
            inst fn get_canBlock() -> bool;
            inst fn get_canInvite() -> bool;
            inst fn get_canJoin() -> bool;
            inst fn get_canKick() -> bool;
            inst fn get_canLeave() -> bool;
            inst fn get_canUnblock() -> bool;
            inst fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            inst fn get_connectedPlayer() -> __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>;
            inst fn get_currentPartySize() -> i32;
            inst fn get_isMe() -> bool;
            inst fn get_isMyPartyOwner() -> bool;
            inst fn get_isWaitingOnInvite() -> bool;
            inst fn get_isWaitingOnJoin() -> bool;
            inst fn get_requiresPassword() -> bool;
            inst fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
            inst fn get_sortIndex() -> i32;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_NetworkPlayerModel_1+NetworkServer")]
cordl_type! {
    #[il2cpp("", "NetworkPlayerModel`1/NetworkServer", feature = "NetworkPlayerModel_1+NetworkServer")]
    class NetworkPlayerModel_1_NetworkServer<T>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::INetworkPlayer,
        }
        fields {
            pub _playerModel: __il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1<T>>,
            pub _code: __il::Gc<__il::Il2CppString>,
            pub _selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub _configuration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub _currentPlayerCount: i32,
            pub _lastUpdateTime: f32,
        }
        methods {
            inst fn Block();
            inst fn INetworkPlayer_get_userId() -> __il::Gc<__il::Il2CppString> = "INetworkPlayer.get_userId";
            inst fn INetworkPlayer_get_userName() -> __il::Gc<__il::Il2CppString> = "INetworkPlayer.get_userName";
            inst fn Invite();
            inst fn Join_0() = "Join";
            inst fn Join_Il2CppString1(password: __il::Gc<__il::Il2CppString>) = "Join";
            inst fn Kick();
            inst fn Leave();
            ctor fn New(playerModel: __il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1<T>>, code: __il::Gc<__il::Il2CppString>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration);
            inst fn SendInviteResponse(accept: bool);
            inst fn SendJoinResponse(accept: bool);
            inst fn Unblock();
            inst fn Update(currentPlayerCount: i32);
            inst fn _ctor(playerModel: __il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1<T>>, code: __il::Gc<__il::Il2CppString>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration) = ".ctor";
            inst fn get_canBlock() -> bool;
            inst fn get_canInvite() -> bool;
            inst fn get_canJoin() -> bool;
            inst fn get_canKick() -> bool;
            inst fn get_canLeave() -> bool;
            inst fn get_canUnblock() -> bool;
            inst fn get_code() -> __il::Gc<__il::Il2CppString>;
            inst fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            inst fn get_connectedPlayer() -> __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>;
            inst fn get_currentPartySize() -> i32;
            inst fn get_hasTimedOut() -> bool;
            inst fn get_isMe() -> bool;
            inst fn get_isMyPartyOwner() -> bool;
            inst fn get_isWaitingOnInvite() -> bool;
            inst fn get_isWaitingOnJoin() -> bool;
            inst fn get_requiresPassword() -> bool;
            inst fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
            inst fn get_serverName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_NetworkPlayerModel_1+StartClientPartyConfig")]
cordl_type! {
    #[il2cpp("", "NetworkPlayerModel`1/StartClientPartyConfig", feature = "NetworkPlayerModel_1+StartClientPartyConfig")]
    class NetworkPlayerModel_1_StartClientPartyConfig<T>: crate::GlobalNamespace::BaseNetworkPlayerModel_PartyConfig {
        implements {
            crate::GlobalNamespace::INetworkPlayerModelPartyConfig_1<__il::Gc<crate::GlobalNamespace::NetworkPlayerModel_1<T>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
