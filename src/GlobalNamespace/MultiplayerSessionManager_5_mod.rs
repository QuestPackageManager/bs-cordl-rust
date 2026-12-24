use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerSessionManager_5")]
cordl_type! {
    #[il2cpp("", "MultiplayerSessionManager`5", feature = "MultiplayerSessionManager_5")]
    class MultiplayerSessionManager_5<TMessageType, TConnectedPlayerSessionManager, TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>: crate::GlobalNamespace::StandaloneMonobehavior, contract = MultiplayerSessionManager_5_Methods, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IMultiplayerSessionManager_1<TConnectedPlayer>,
            crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<TMessageType, TConnectedPlayer>,
        }
        fields {
            pub _packetSerializer: __il::Gc<crate::GlobalNamespace::NetworkPacketSerializer_2<TMessageType, TConnectedPlayer>>,
            pub _connectedPlayers: __il::Gc<crate::System::Collections::Generic::List_1<TConnectedPlayer>>,
            pub _localPlayerState: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _maxPlayerCount: i32,
            pub _connectionState: crate::GlobalNamespace::MultiplayerSessionManager_5_ConnectionState<TMessageType, TConnectedPlayerSessionManager, TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>,
            pub _freeSortIndices: __il::Gc<crate::System::Collections::Generic::Queue_1<i32>>,
            pub connectedEvent: __il::Gc<crate::System::Action>,
            pub connectionFailedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>,
            pub playerConnectedEvent: __il::Gc<crate::System::Action_1<TConnectedPlayer>>,
            pub playerDisconnectedEvent: __il::Gc<crate::System::Action_1<TConnectedPlayer>>,
            pub playerStateChangedEvent: __il::Gc<crate::System::Action_1<TConnectedPlayer>>,
            pub connectionOwnerStateChangedEvent: __il::Gc<crate::System::Action_1<TConnectedPlayer>>,
            pub disconnectedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>,
            pub pollUpdateEvent: __il::Gc<crate::System::Action>,
            pub _connectionOwner_k__BackingField: TConnectedPlayer,
            pub _connectedPlayerManager: TConnectedPlayerSessionManager,
        }
        consts {
            kMultiplayerSessionState: &'static str = "multiplayer_session";
        }
        types {
            #[cfg(feature = "MultiplayerSessionManager_5+ConnectionState")]
            pub ConnectionState = crate::GlobalNamespace::MultiplayerSessionManager_5_ConnectionState<TMessageType, TConnectedPlayerSessionManager, TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>;
        }
        methods {
            inst fn Disconnect();
            inst fn EndSession();
            inst fn GetConnectedPlayer(i: i32) -> TConnectedPlayer;
            inst fn GetNextAvailableSortIndex() -> i32;
            inst fn GetPlayerByUserId(userId: __il::Gc<__il::Il2CppString>) -> TConnectedPlayer;
            inst fn HandleConnected();
            inst fn HandleConnectionFailed(reason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn HandleDisconnected(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleInitialized();
            inst fn HandlePlayerConnected(player: TConnectedPlayer);
            inst fn HandlePlayerDisconnected(player: TConnectedPlayer);
            inst fn HandlePlayerLatencyInitialized(player: TConnectedPlayer);
            inst fn HandlePlayerOrderChanged(player: TConnectedPlayer);
            inst fn HandlePlayerStateChanged(player: TConnectedPlayer);
            inst fn HandleSyncTimeInitialized();
            inst fn KickPlayer(userId: __il::Gc<__il::Il2CppString>);
            inst fn LateUpdate();
            inst fn LocalPlayerHasState(state: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            virtual(11) fn OnApplicationPause(pauseStatus: bool);
            virtual(10) fn OnDestroy();
            inst fn RegisterCallback<T>(serializerType: TMessageType, callback: __il::Gc<crate::System::Action_2<T, TConnectedPlayer>>, constructor: __il::Gc<crate::System::Func_1<T>>);
            virtual(59) fn RegisterGameSpecificEventHandlers();
            inst fn RegisterSerializer(serializerType: TMessageType, subSerializer: __il::Gc<crate::GlobalNamespace::INetworkPacketSubSerializer_1<TConnectedPlayer>>);
            inst fn Send<T>(message: T);
            inst fn SendToPlayer<T>(message: T, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn SendUnreliable<T>(message: T);
            inst fn SendUnreliableEncryptedToPlayer<T>(message: T, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn SendUnreliableFromPlayerToPlayer<T>(message: T, fromPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>, toPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn SendUnreliableOnlyToFirstDegreeConnections<T>(message: T);
            inst fn SetLocalPlayerState(state: __il::Gc<__il::Il2CppString>, hasState: bool);
            inst fn SetMaxPlayerCount(maxPlayerCount: i32);
            inst fn ShouldKickPlayer(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>, reason: __il::ByRefMut<crate::GlobalNamespace::DisconnectedReason>) -> bool;
            virtual(8) fn Start();
            inst fn StartSession(connectedPlayerManager: TConnectedPlayerSessionManager, multiplayerSessionInitializer: __il::Gc<crate::GlobalNamespace::IMultiplayerSessionManager_1_IMultiplayerSessionInitializer<TConnectedPlayer>>);
            inst fn TryUpdateConnectedPlayer(player: TConnectedPlayer, isPlayerConnected: bool) -> bool;
            inst fn UnregisterCallback<T>(serializerType: TMessageType);
            virtual(60) fn UnregisterGameSpecificEventHandlers();
            inst fn UnregisterSerializer(serializerType: TMessageType, subSerializer: __il::Gc<crate::GlobalNamespace::INetworkPacketSubSerializer_1<TConnectedPlayer>>);
            virtual(9) fn Update();
            inst fn UpdateConnectionState(updateReason: crate::GlobalNamespace::UpdateConnectionStateReason, disconnectedReason: crate::GlobalNamespace::DisconnectedReason, connectionFailedReason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn _ctor() = ".ctor";
            inst fn add_connectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_connectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn add_connectionOwnerStateChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn add_disconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn add_playerConnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn add_playerDisconnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn add_playerStateChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn add_pollUpdateEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_connectedPlayerCount() -> i32;
            inst fn get_connectedPlayerManager() -> TConnectedPlayerSessionManager;
            inst fn get_connectedPlayers() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<TConnectedPlayer>>;
            inst fn get_connectionOwner() -> TConnectedPlayer;
            inst fn get_isConnected() -> bool;
            inst fn get_isConnecting() -> bool;
            inst fn get_isConnectingOrConnected() -> bool;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_isDisconnecting() -> bool;
            inst fn get_isSpectating() -> bool;
            inst fn get_isSyncTimeInitialized() -> bool;
            inst fn get_localPlayer() -> TConnectedPlayer;
            inst fn get_maxPlayerCount() -> i32;
            inst fn get_syncTime() -> i64;
            inst fn remove_connectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_connectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn remove_connectionOwnerStateChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn remove_disconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn remove_playerConnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn remove_playerDisconnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn remove_playerStateChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn remove_pollUpdateEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_connectionOwner(value: TConnectedPlayer);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerSessionManager_5+ConnectionState")]
cordl_type! {
    #[il2cpp("", "MultiplayerSessionManager`5/ConnectionState")]
    enum MultiplayerSessionManager_5_ConnectionState<TMessageType, TConnectedPlayerSessionManager, TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>: i32 {
        Connected = 2i32,
        Connecting = 1i32,
        Disconnected = 0i32,
        Disconnecting = 3i32,
    }
}
