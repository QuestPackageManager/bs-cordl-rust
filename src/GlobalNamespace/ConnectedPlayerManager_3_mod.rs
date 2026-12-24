use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConnectedPlayerManager_3")]
cordl_type! {
    #[il2cpp("", "ConnectedPlayerManager`3", feature = "ConnectedPlayerManager_3")]
    class ConnectedPlayerManager_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>: crate::GlobalNamespace::ConnectedPlayerManager, contract = ConnectedPlayerManager_3_Methods {
        implements {
            crate::GlobalNamespace::INetworkPacketProcessedHandler_1<TConnectedPlayer>,
            crate::System::IDisposable,
        }
        fields {
            pub connectedEvent: __il::Gc<crate::System::Action>,
            pub initializedEvent: __il::Gc<crate::System::Action>,
            pub disconnectedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>,
            pub connectionFailedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>,
            pub playerConnectedEvent: __il::Gc<crate::System::Action_1<TConnectedPlayer>>,
            pub playerDisconnectedEvent: __il::Gc<crate::System::Action_1<TConnectedPlayer>>,
            pub playerStateChangedEvent: __il::Gc<crate::System::Action_1<TConnectedPlayer>>,
            pub playerOrderChangedEvent: __il::Gc<crate::System::Action_1<TConnectedPlayer>>,
            pub playerLatencyInitializedEvent: __il::Gc<crate::System::Action_1<TConnectedPlayer>>,
            pub syncTimeInitializedEvent: __il::Gc<crate::System::Action>,
            pub packetReceivedEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub _startTicks: i64,
            pub _syncTimeOffset: __il::Gc<crate::GlobalNamespace::LongRollingAverage>,
            pub _timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>,
            pub _taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>,
            pub _connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>,
            pub _connectedPlayerFactory: __il::Gc<crate::GlobalNamespace::IConnectedPlayerFactory_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>>,
            pub _temporaryDataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
            pub _temporaryEncryptedDataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
            pub _reliableDataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
            pub _unreliableDataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
            pub _players: __il::Gc<crate::System::Collections::Generic::List_1<TConnectedPlayerImpl>>,
            pub _localPlayerState: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _encryptionKeys: __il::Gc<crate::GlobalNamespace::IDiffieHellmanKeyPair>,
            pub _encryptionRandom: __il::Gc<__il::Il2CppArray<u8>>,
            pub _localPlayer: TConnectedPlayerImpl,
            pub _lastConnectionId: u8,
            pub _lastPollTime: i64,
            pub _lastPollFrame: i32,
            pub _lastPingTime: i64,
            pub _messageSerializer: __il::Gc<crate::GlobalNamespace::NetworkPacketSerializer_2<crate::GlobalNamespace::ConnectedPlayerManager_InternalMessageType, TConnectedPlayer>>,
        }
        methods {
            inst fn AddPlayer(player: TConnectedPlayerImpl);
            inst fn Disconnect(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn Dispose();
            virtual(9) fn DisposeGameSpecificResources();
            inst fn FlushReliableQueue();
            inst fn FlushUnreliableQueue();
            inst fn GetConnectedPlayer(index: i32) -> TConnectedPlayerImpl;
            inst fn GetConnectionManager<T>() -> T;
            inst fn GetNextConnectionId() -> u8;
            inst fn GetPlayer_IConnection_u8_1(connection: __il::Gc<crate::GlobalNamespace::IConnection>, remoteConnectionId: u8) -> TConnectedPlayerImpl = "GetPlayer";
            inst fn GetPlayer_Il2CppString2(userId: __il::Gc<__il::Il2CppString>) -> TConnectedPlayerImpl = "GetPlayer";
            inst fn GetPlayer_u8_0(connectionId: u8) -> TConnectedPlayerImpl = "GetPlayer";
            inst fn HandleConnected();
            inst fn HandleConnectionConnected(connection: __il::Gc<crate::GlobalNamespace::IConnection>);
            inst fn HandleConnectionDisconnected(connection: __il::Gc<crate::GlobalNamespace::IConnection>, disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleConnectionFailed(reason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn HandleDisconnected(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            virtual(6) fn HandleGameSpecificConnected();
            virtual(7) fn HandleGameSpecificPlayerAdded(player: TConnectedPlayerImpl);
            abstract(8) fn HandleGameSpecificPlayerIdentityUpdate(identityData: TGameSpecificIdentityData, iPlayer: TConnectedPlayer);
            inst fn HandleInitialized();
            inst fn HandleKickPlayerPacket(packet: __il::Gc<crate::GlobalNamespace::KickPlayerPacket>, iPlayer: TConnectedPlayer);
            inst fn HandleNetworkReceive(connection: __il::Gc<crate::GlobalNamespace::IConnection>, reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, deliveryMethod: crate::BGNet::Core::DeliveryMethod);
            inst fn HandlePacketProcessed(packetTypeName: __il::Gc<__il::Il2CppString>, player: TConnectedPlayer);
            inst fn HandlePing(packet: __il::Gc<crate::GlobalNamespace::PingPacket>, player: TConnectedPlayer);
            inst fn HandlePlayerIdentityUpdate(packet: __il::Gc<crate::GlobalNamespace::PlayerIdentityPacket_1<TGameSpecificIdentityData>>, iPlayer: TConnectedPlayer);
            inst fn HandlePlayerSortOrderUpdate(packet: __il::Gc<crate::GlobalNamespace::PlayerSortOrderPacket>, iPlayer: TConnectedPlayer);
            inst fn HandlePlayerStateUpdate(packet: __il::Gc<crate::GlobalNamespace::PlayerStatePacket>, iPlayer: TConnectedPlayer);
            inst fn HandlePong(packet: __il::Gc<crate::GlobalNamespace::PongPacket>, player: TConnectedPlayer);
            inst fn HandleServerPlayerConnected(packet: __il::Gc<crate::GlobalNamespace::PlayerConnectedPacket>, iPlayer: TConnectedPlayer);
            inst fn HandleServerPlayerDisconnected(packet: __il::Gc<crate::GlobalNamespace::PlayerDisconnectedPacket>, iPlayer: TConnectedPlayer);
            inst fn HandleSyncTimePacket(packet: __il::Gc<crate::GlobalNamespace::SyncTimePacket>, player: TConnectedPlayer);
            inst fn InitializePlayerEncryption(player: TConnectedPlayerImpl);
            inst fn KickPlayer(userId: __il::Gc<__il::Il2CppString>, disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn Log(message: __il::Gc<__il::Il2CppString>);
            ctor fn New(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>, connectedPlayerFactory: __il::Gc<crate::GlobalNamespace::IConnectedPlayerFactory_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>>);
            inst fn NotifyPlayerStateChangedEvent(player: TConnectedPlayer);
            inst fn PollLateUpdateOptional();
            inst fn PollUpdate(frameCount: i32);
            inst fn RegisterSerializer(serializerType: crate::GlobalNamespace::ConnectedPlayerManager_MessageType, subSerializer: __il::Gc<crate::GlobalNamespace::INetworkPacketSubSerializer_1<TConnectedPlayer>>);
            inst fn RemoveAllPlayers(reason: crate::GlobalNamespace::DisconnectedReason);
            inst fn RemovePlayer(player: TConnectedPlayerImpl, reason: crate::GlobalNamespace::DisconnectedReason);
            inst fn ResetLocalState();
            inst fn Send<T>(message: T);
            inst fn SendImmediately(message: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>, onlyFirstDegree: bool);
            inst fn SendImmediatelyExcludingPlayer(message: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>, excludingPlayer: TConnectedPlayerImpl, onlyFirstDegree: bool);
            inst fn SendImmediatelyFromPlayer(message: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>, fromPlayer: TConnectedPlayerImpl, onlyFirstDegree: bool);
            inst fn SendImmediatelyFromPlayerToPlayer(message: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>, fromPlayer: TConnectedPlayerImpl, toPlayer: TConnectedPlayerImpl);
            inst fn SendImmediatelyFromPlayerToPlayerUnreliable<T>(message: T, fromPlayer: TConnectedPlayerImpl, toPlayer: TConnectedPlayerImpl);
            inst fn SendImmediatelyToPlayer(message: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>, toPlayer: TConnectedPlayerImpl);
            inst fn SendToPlayer<T>(message: T, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn SendUnreliable<T>(message: T);
            inst fn SendUnreliableEncryptedToPlayer<T>(message: T, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn SendUnreliableFromPlayerToPlayer<T>(message: T, fromPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>, toPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn SendUnreliableOnlyToFirstDegreeConnections<T>(message: T);
            inst fn SetLocalPlayerSortIndex(sortIndex: i32);
            inst fn SetLocalPlayerState(state: __il::Gc<__il::Il2CppString>, setState: bool);
            inst fn SetPlayerSortIndex(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>, sortIndex: i32);
            inst fn UnregisterSerializer(serializerType: crate::GlobalNamespace::ConnectedPlayerManager_MessageType, subSerializer: __il::Gc<crate::GlobalNamespace::INetworkPacketSubSerializer_1<TConnectedPlayer>>);
            inst fn Write(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, packet: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>);
            inst fn WriteOne(senderId: u8, receiverId: u8, message: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>) -> __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>;
            inst fn WriteOneEncrypted(encryptionState: __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>, senderId: u8, receiverId: u8, message: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>) -> __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>;
            inst fn WriteOneOnlyToFirstDegreeConnections(senderId: u8, message: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>) -> __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>;
            inst fn _ctor(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>, connectedPlayerFactory: __il::Gc<crate::GlobalNamespace::IConnectedPlayerFactory_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>>) = ".ctor";
            inst fn add_connectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_connectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn add_disconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn add_initializedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_packetReceivedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn add_playerConnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn add_playerDisconnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn add_playerLatencyInitializedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn add_playerOrderChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn add_playerStateChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn add_syncTimeInitializedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_connectedPlayerCount() -> i32;
            inst fn get_isConnected() -> bool;
            inst fn get_isConnectedOrConnecting() -> bool;
            inst fn get_isConnecting() -> bool;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_isDisconnecting() -> bool;
            inst fn get_localPlayer() -> TConnectedPlayer;
            inst fn get_runTime() -> i64;
            inst fn get_syncTime() -> i64;
            inst fn get_syncTimeInitialized() -> bool;
            inst fn remove_connectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_connectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn remove_disconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn remove_initializedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_packetReceivedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_playerConnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn remove_playerDisconnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn remove_playerLatencyInitializedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn remove_playerOrderChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn remove_playerStateChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            inst fn remove_syncTimeInitializedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
