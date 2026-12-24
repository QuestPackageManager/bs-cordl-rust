use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLibConnectionManager")]
cordl_type! {
    #[il2cpp("", "LiteNetLibConnectionManager", feature = "LiteNetLibConnectionManager")]
    class LiteNetLibConnectionManager: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IConnectionManager,
            crate::GlobalNamespace::IPollable,
            crate::LiteNetLib::INetEventListener,
            crate::System::IAsyncDisposable,
            crate::System::IDisposable,
        }
        fields {
            pub _unconnectedPacketHeader: __il::Gc<__il::Il2CppArray<u8>>,
            pub _netManager: __il::Gc<crate::LiteNetLib::NetManager>,
            pub _encryptionLayer: __il::Gc<crate::GlobalNamespace::PacketEncryptionLayer>,
            pub _taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>,
            pub _connections: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LiteNetLibConnectionManager_NetPeerConnection>>>,
            pub _pendingConnections: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LiteNetLibConnectionManager_NetPeerConnection>>>,
            pub _pendingRequests: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LiteNetLibConnectionManager_NetPeerConnectionRequest>>>,
            pub _pendingReconnections: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Net::IPEndPoint>>>,
            pub _userId: __il::Gc<__il::Il2CppString>,
            pub _userName: __il::Gc<__il::Il2CppString>,
            pub _connectionRequestHandler: __il::Gc<crate::GlobalNamespace::IConnectionRequestHandler>,
            pub _mode: crate::GlobalNamespace::LiteNetLibConnectionManager_NetworkMode,
            pub _connectionState: crate::GlobalNamespace::LiteNetLibConnectionManager_ConnectionState,
            pub _backgroundSentryDisconnectCts: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _backgroundSentryShutdownCts: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _sentryDisconnected: bool,
            pub _sentryShutdown: bool,
            pub _lastPollUpdateTime: i64,
            pub _lastStatisticsUpdateTime: i64,
            pub _compatibilityVersion: __il::Gc<__il::Il2CppString>,
            pub onInitializedEvent: __il::Gc<crate::System::Action>,
            pub onConnectedEvent: __il::Gc<crate::System::Action>,
            pub onDisconnectedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>,
            pub onConnectionFailedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>,
            pub onConnectionConnectedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>,
            pub onConnectionDisconnectedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>,
            pub onReceivedDataEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>,
            pub onReceiveUnconnectedDataEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Net::IPEndPoint>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>>>,
            pub onStatisticsUpdatedEvent: __il::Gc<crate::GlobalNamespace::NetworkStatisticsState_NetworkStatisticsUpdateDelegate>,
        }
        consts {
            kBackgroundDisconnectTimeout: i64 = 1200000000i64;
            kBackgroundShutdownTimeout: i64 = 9000000000i64;
            kStatisticsUpdateInterval: i64 = 300000000i64;
        }
        types {
            #[cfg(feature = "LiteNetLibConnectionManager+ConnectToServerParams")]
            pub ConnectToServerParams = crate::GlobalNamespace::LiteNetLibConnectionManager_ConnectToServerParams;
            #[cfg(feature = "LiteNetLibConnectionManager+ConnectionState")]
            pub ConnectionState = crate::GlobalNamespace::LiteNetLibConnectionManager_ConnectionState;
            #[cfg(feature = "LiteNetLibConnectionManager+LiteNetLibConnectionParamsBase")]
            pub LiteNetLibConnectionParamsBase = crate::GlobalNamespace::LiteNetLibConnectionManager_LiteNetLibConnectionParamsBase;
            #[cfg(feature = "LiteNetLibConnectionManager+NetPeerConnection")]
            pub NetPeerConnection = crate::GlobalNamespace::LiteNetLibConnectionManager_NetPeerConnection;
            #[cfg(feature = "LiteNetLibConnectionManager+NetPeerConnectionRequest")]
            pub NetPeerConnectionRequest = crate::GlobalNamespace::LiteNetLibConnectionManager_NetPeerConnectionRequest;
            #[cfg(feature = "LiteNetLibConnectionManager+NetworkMode")]
            pub NetworkMode = crate::GlobalNamespace::LiteNetLibConnectionManager_NetworkMode;
            #[cfg(feature = "LiteNetLibConnectionManager+StartClientParams")]
            pub StartClientParams = crate::GlobalNamespace::LiteNetLibConnectionManager_StartClientParams;
            #[cfg(feature = "LiteNetLibConnectionManager+StartServerParams")]
            pub StartServerParams = crate::GlobalNamespace::LiteNetLibConnectionManager_StartServerParams;
        }
        methods {
            inst fn AcceptAllPendingRequests();
            inst fn BackgroundDisconnectSentry() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn BackgroundShutdownSentry() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn CheckSentryState();
            inst fn ConnectToEndPoint(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, remoteUserId: __il::Gc<__il::Il2CppString>, remoteUserName: __il::Gc<__il::Il2CppString>, remoteUserIsConnectionOwner: bool);
            inst fn CreatePendingConnection(peer: __il::Gc<crate::LiteNetLib::NetPeer>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            inst fn Disconnect(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn DisconnectInternal(disconnectedReason: crate::GlobalNamespace::DisconnectedReason, connectionFailedReason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn Dispose();
            inst fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            inst fn DisposeInternal();
            static fn FromLiteNetDeliveryMethod(deliveryMethod: crate::LiteNetLib::DeliveryMethod) -> crate::BGNet::Core::DeliveryMethod;
            inst fn GetConnectionMessage() -> __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>;
            inst fn GetConnection_NetPeer1(peer: __il::Gc<crate::LiteNetLib::NetPeer>) -> __il::Gc<crate::GlobalNamespace::LiteNetLibConnectionManager_NetPeerConnection> = "GetConnection";
            inst fn GetConnection_i32_0(index: i32) -> __il::Gc<crate::GlobalNamespace::IConnection> = "GetConnection";
            static fn GetLogFormatConnection(netPeerConnection: __il::Gc<crate::GlobalNamespace::LiteNetLibConnectionManager_NetPeerConnection>) -> __il::Gc<__il::Il2CppString>;
            static fn GetLogFormatUserInfo(userName: __il::Gc<__il::Il2CppString>, userId: __il::Gc<__il::Il2CppString>, ipEndPoint: __il::Gc<crate::System::Net::IPEndPoint>) -> __il::Gc<__il::Il2CppString>;
            inst fn HasConnectionToEndPoint(endPoint: __il::Gc<crate::System::Net::IPEndPoint>) -> bool;
            inst fn HasPendingConnectionToEndPoint(endPoint: __il::Gc<crate::System::Net::IPEndPoint>) -> bool;
            inst fn Init<T>(initParams: __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<T>>) -> bool;
            inst fn IsConnectedToUser(userId: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn LiteNetLib_INetEventListener_OnConnectionRequest(request: __il::Gc<crate::LiteNetLib::ConnectionRequest>) = "LiteNetLib.INetEventListener.OnConnectionRequest";
            inst fn LiteNetLib_INetEventListener_OnNetworkError(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, socketError: crate::System::Net::Sockets::SocketError) = "LiteNetLib.INetEventListener.OnNetworkError";
            inst fn LiteNetLib_INetEventListener_OnNetworkLatencyUpdate(peer: __il::Gc<crate::LiteNetLib::NetPeer>, latencyMs: i32) = "LiteNetLib.INetEventListener.OnNetworkLatencyUpdate";
            inst fn LiteNetLib_INetEventListener_OnNetworkReceive(peer: __il::Gc<crate::LiteNetLib::NetPeer>, reader: __il::Gc<crate::LiteNetLib::NetPacketReader>, deliveryMethod: crate::LiteNetLib::DeliveryMethod) = "LiteNetLib.INetEventListener.OnNetworkReceive";
            inst fn LiteNetLib_INetEventListener_OnNetworkReceiveUnconnected(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, reader: __il::Gc<crate::LiteNetLib::NetPacketReader>, messageType: crate::LiteNetLib::UnconnectedMessageType) = "LiteNetLib.INetEventListener.OnNetworkReceiveUnconnected";
            inst fn LiteNetLib_INetEventListener_OnPeerConnected(peer: __il::Gc<crate::LiteNetLib::NetPeer>) = "LiteNetLib.INetEventListener.OnPeerConnected";
            inst fn LiteNetLib_INetEventListener_OnPeerDisconnected(peer: __il::Gc<crate::LiteNetLib::NetPeer>, disconnectInfo: crate::LiteNetLib::DisconnectInfo) = "LiteNetLib.INetEventListener.OnPeerDisconnected";
            inst fn Log(msg: __il::Gc<__il::Il2CppString>);
            inst fn LogError(msg: __il::Gc<__il::Il2CppString>);
            ctor fn New_0();
            ctor fn New_ITimeProvider_ITaskUtility1(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>);
            static fn NoDomainReloadInit();
            inst fn PollUpdate();
            inst fn RemoveConnection(netPeer: __il::Gc<crate::LiteNetLib::NetPeer>, reason: crate::LiteNetLib::DisconnectReason);
            inst fn SendToAll_IConnection1(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod, excludingConnection: __il::Gc<crate::GlobalNamespace::IConnection>) = "SendToAll";
            inst fn SendToAll_NetDataWriter_DeliveryMethod0(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod) = "SendToAll";
            inst fn SendUnconnectedMessage(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn StartBackgroundSentry();
            inst fn ToConnectionFailedReason(disconnectReason: crate::LiteNetLib::DisconnectReason) -> crate::GlobalNamespace::ConnectionFailedReason;
            inst fn ToDisconnectedReason(disconnectReason: crate::LiteNetLib::DisconnectReason) -> crate::GlobalNamespace::DisconnectedReason;
            static fn ToLiteNetDeliveryMethod(deliveryMethod: crate::BGNet::Core::DeliveryMethod) -> crate::LiteNetLib::DeliveryMethod;
            inst fn TryAccept(request: __il::Gc<crate::LiteNetLib::ConnectionRequest>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            inst fn TryDisconnect(reason: crate::LiteNetLib::DisconnectReason);
            inst fn TryStartNetManager(port: i32, enableBackgroundSentry: bool) -> bool;
            inst fn UpdateStatistics();
            inst fn _DisposeAsync_b__101_0() = "<DisposeAsync>b__101_0";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ITimeProvider_ITaskUtility1(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>) = ".ctor";
            inst fn add_onConnectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_onConnectionConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>);
            inst fn add_onConnectionDisconnectedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>);
            inst fn add_onConnectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn add_onDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn add_onInitializedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_onReceiveUnconnectedDataEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Net::IPEndPoint>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>>>);
            inst fn add_onReceivedDataEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>);
            inst fn add_onStatisticsUpdatedEvent(value: __il::Gc<crate::GlobalNamespace::NetworkStatisticsState_NetworkStatisticsUpdateDelegate>);
            inst fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_connectionCount() -> i32;
            inst fn get_connectionRequestHandler() -> __il::Gc<crate::GlobalNamespace::IConnectionRequestHandler>;
            inst fn get_encryptionLayer() -> __il::Gc<crate::GlobalNamespace::PacketEncryptionLayer>;
            inst fn get_hasConnectionOwner() -> bool;
            inst fn get_isClient() -> bool;
            inst fn get_isConnected() -> bool;
            inst fn get_isConnecting() -> bool;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_isDisconnecting() -> bool;
            inst fn get_isDisposed() -> bool;
            inst fn get_isServer() -> bool;
            inst fn get_port() -> i32;
            inst fn get_unconnectedPacketHeader() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_onConnectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_onConnectionConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>);
            inst fn remove_onConnectionDisconnectedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>);
            inst fn remove_onConnectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn remove_onDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn remove_onInitializedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_onReceiveUnconnectedDataEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Net::IPEndPoint>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>>>);
            inst fn remove_onReceivedDataEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>);
            inst fn remove_onStatisticsUpdatedEvent(value: __il::Gc<crate::GlobalNamespace::NetworkStatisticsState_NetworkStatisticsUpdateDelegate>);
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLibConnectionManager+ConnectToServerParams")]
cordl_type! {
    #[il2cpp("", "LiteNetLibConnectionManager/ConnectToServerParams", feature = "LiteNetLibConnectionManager+ConnectToServerParams")]
    class LiteNetLibConnectionManager_ConnectToServerParams: crate::GlobalNamespace::LiteNetLibConnectionManager_LiteNetLibConnectionParamsBase {
        fields {
            pub userId: __il::Gc<__il::Il2CppString>,
            pub userName: __il::Gc<__il::Il2CppString>,
            pub endPoint: __il::Gc<crate::System::Net::IPEndPoint>,
            pub serverUserId: __il::Gc<__il::Il2CppString>,
            pub serverUserName: __il::Gc<__il::Il2CppString>,
            pub serverIsConnectionOwner: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLibConnectionManager+ConnectionState")]
cordl_type! {
    #[il2cpp("", "LiteNetLibConnectionManager/ConnectionState")]
    enum LiteNetLibConnectionManager_ConnectionState: i32 {
        Connected = 2i32,
        Connecting = 1i32,
        Disconnecting = 3i32,
        Unconnected = 0i32,
    }
}
#[cfg(feature = "cordl_class_LiteNetLibConnectionManager+LiteNetLibConnectionParamsBase")]
cordl_type! {
    #[il2cpp("", "LiteNetLibConnectionManager/LiteNetLibConnectionParamsBase", feature = "LiteNetLibConnectionManager+LiteNetLibConnectionParamsBase")]
    class LiteNetLibConnectionManager_LiteNetLibConnectionParamsBase: __il::Il2CppObject, contract = LiteNetLibConnectionManager_LiteNetLibConnectionParamsBase_Methods {
        implements {
            crate::GlobalNamespace::IConnectionInitParams_1<__il::Gc<crate::GlobalNamespace::LiteNetLibConnectionManager>>,
        }
        fields {
            pub connectionRequestHandler: __il::Gc<crate::GlobalNamespace::IConnectionRequestHandler>,
            pub port: i32,
            pub filterUnencryptedTraffic: bool,
            pub enableUnconnectedMessages: bool,
            pub enableBackgroundSentry: bool,
            pub enableStatistics: bool,
            pub disconnectTimeoutMs: i32,
            pub compatibilityVersion: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLibConnectionManager+NetPeerConnection")]
cordl_type! {
    #[il2cpp("", "LiteNetLibConnectionManager/NetPeerConnection", feature = "LiteNetLibConnectionManager+NetPeerConnection")]
    class LiteNetLibConnectionManager_NetPeerConnection: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IConnection,
            crate::System::IEquatable_1<__il::Gc<crate::GlobalNamespace::LiteNetLibConnectionManager_NetPeerConnection>>,
        }
        fields {
            pub _userId: __il::Gc<__il::Il2CppString>,
            pub _userName: __il::Gc<__il::Il2CppString>,
            pub _isConnectionOwner: bool,
            pub netPeer: __il::Gc<crate::LiteNetLib::NetPeer>,
            pub _compatibilityVersion: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Disconnect();
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_LiteNetLibConnectionManager_NetPeerConnection0(other: __il::Gc<crate::GlobalNamespace::LiteNetLibConnectionManager_NetPeerConnection>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(netPeer: __il::Gc<crate::LiteNetLib::NetPeer>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            inst fn Send(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod);
            inst fn _ctor(netPeer: __il::Gc<crate::LiteNetLib::NetPeer>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLibConnectionManager+NetPeerConnectionRequest")]
cordl_type! {
    #[il2cpp("", "LiteNetLibConnectionManager/NetPeerConnectionRequest", feature = "LiteNetLibConnectionManager+NetPeerConnectionRequest")]
    class LiteNetLibConnectionManager_NetPeerConnectionRequest: __il::Il2CppObject {
        fields {
            pub _userId: __il::Gc<__il::Il2CppString>,
            pub _userName: __il::Gc<__il::Il2CppString>,
            pub _isConnectionOwner: bool,
            pub _request: __il::Gc<crate::LiteNetLib::ConnectionRequest>,
            pub _compatibilityVersion: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Accept() -> __il::Gc<crate::LiteNetLib::NetPeer>;
            ctor fn New(request: __il::Gc<crate::LiteNetLib::ConnectionRequest>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(request: __il::Gc<crate::LiteNetLib::ConnectionRequest>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_endPoint() -> __il::Gc<crate::System::Net::IPEndPoint>;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLibConnectionManager+NetworkMode")]
cordl_type! {
    #[il2cpp("", "LiteNetLibConnectionManager/NetworkMode")]
    enum LiteNetLibConnectionManager_NetworkMode: i32 {
        Client = 1i32,
        None = 0i32,
        Server = 2i32,
    }
}
#[cfg(feature = "cordl_class_LiteNetLibConnectionManager+StartClientParams")]
cordl_type! {
    #[il2cpp("", "LiteNetLibConnectionManager/StartClientParams", feature = "LiteNetLibConnectionManager+StartClientParams")]
    class LiteNetLibConnectionManager_StartClientParams: crate::GlobalNamespace::LiteNetLibConnectionManager_LiteNetLibConnectionParamsBase {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLibConnectionManager+StartServerParams")]
cordl_type! {
    #[il2cpp("", "LiteNetLibConnectionManager/StartServerParams", feature = "LiteNetLibConnectionManager+StartServerParams")]
    class LiteNetLibConnectionManager_StartServerParams: crate::GlobalNamespace::LiteNetLibConnectionManager_LiteNetLibConnectionParamsBase {
        fields {
            pub userId: __il::Gc<__il::Il2CppString>,
            pub userName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
