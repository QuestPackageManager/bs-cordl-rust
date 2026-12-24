use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceConnectionManager")]
cordl_type! {
    #[il2cpp("", "IgnoranceConnectionManager", feature = "IgnoranceConnectionManager")]
    class IgnoranceConnectionManager: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IConnectionManager,
            crate::GlobalNamespace::IPollable,
            crate::System::IAsyncDisposable,
            crate::System::IDisposable,
        }
        fields {
            pub onInitializedEvent: __il::Gc<crate::System::Action>,
            pub onConnectedEvent: __il::Gc<crate::System::Action>,
            pub onDisconnectedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>,
            pub onConnectionFailedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>,
            pub onConnectionConnectedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>,
            pub onConnectionDisconnectedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>,
            pub onReceivedDataEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>,
            pub _userId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _userName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _compatibilityVersion_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _channels: __il::Gc<__il::Il2CppArray<crate::IgnoranceCore::IgnoranceChannelTypes>>,
            pub _state: crate::GlobalNamespace::IgnoranceConnectionManager_ConnectionState,
            pub _client: __il::Gc<crate::IgnoranceCore::IgnoranceClient>,
            pub _server: __il::Gc<crate::IgnoranceCore::IgnoranceServer>,
            pub _connectionRequestHandler: __il::Gc<crate::GlobalNamespace::IConnectionRequestHandler>,
            pub _pendingConnections: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub _connections: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IgnoranceConnectionManager_IgnoranceConnection>>>,
            pub _incomingDataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
            pub _incomingDataReader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>,
            pub _connectionRequestWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
            pub _backgroundSentryDisconnectCts: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _sentryDisconnected: bool,
            pub _lastPollUpdateTime: i64,
            pub _timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>,
            pub _taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>,
            pub _serverUserId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _serverUserName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        consts {
            kBackgroundDisconnectTimeoutMs: i64 = 120000i64;
            kIgnoranceConnectHeader: &'static str = "IgnCon";
            kMaxClientShutdownTimeMs: i32 = 30i32;
            kMaxServerShutdownTimeMs: i32 = 300i32;
        }
        types {
            #[cfg(feature = "IgnoranceConnectionManager+ConnectToServerParams")]
            pub ConnectToServerParams = crate::GlobalNamespace::IgnoranceConnectionManager_ConnectToServerParams;
            #[cfg(feature = "IgnoranceConnectionManager+ConnectionState")]
            pub ConnectionState = crate::GlobalNamespace::IgnoranceConnectionManager_ConnectionState;
            #[cfg(feature = "IgnoranceConnectionManager+IgnoranceConnection")]
            pub IgnoranceConnection = crate::GlobalNamespace::IgnoranceConnectionManager_IgnoranceConnection;
            #[cfg(feature = "IgnoranceConnectionManager+IgnoranceConnectionParamsBase")]
            pub IgnoranceConnectionParamsBase = crate::GlobalNamespace::IgnoranceConnectionManager_IgnoranceConnectionParamsBase;
            #[cfg(feature = "IgnoranceConnectionManager+StartServerParams")]
            pub StartServerParams = crate::GlobalNamespace::IgnoranceConnectionManager_StartServerParams;
        }
        methods {
            inst fn BackgroundDisconnectSentry() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn CheckSentryState();
            inst fn Disconnect(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn DisconnectPeer(peerId: u32, disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn Dispose();
            inst fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            inst fn GetConnection(index: i32) -> __il::Gc<crate::GlobalNamespace::IConnection>;
            inst fn GetConnectionMessage() -> __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>;
            inst fn HandleConnectionEvents();
            inst fn HandleConnectionMessage(peerId: u32, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            inst fn HandleDisconnectionEvents();
            inst fn HandleIncomingEvents();
            inst fn Init<T>(initParams: __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<T>>) -> bool;
            static fn Log(msg: __il::Gc<__il::Il2CppString>);
            static fn LogError(msg: __il::Gc<__il::Il2CppString>);
            ctor fn New_0();
            ctor fn New_ITimeProvider_ITaskUtility1(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>);
            inst fn PollUpdate();
            inst fn Send(peerId: u32, writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod);
            inst fn SendToAll_IConnection1(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod, excludingConnection: __il::Gc<crate::GlobalNamespace::IConnection>) = "SendToAll";
            inst fn SendToAll_NetDataWriter_DeliveryMethod0(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod) = "SendToAll";
            inst fn StartBackgroundSentry();
            static fn ToChannel(deliveryMethod: crate::BGNet::Core::DeliveryMethod) -> u8;
            static fn ToDeliveryMethod(channel: u8) -> crate::BGNet::Core::DeliveryMethod;
            inst fn ToDisconnectedReason(eventType: u8) -> crate::GlobalNamespace::DisconnectedReason;
            inst fn TryGetConnection(peerId: u32, connection: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::IgnoranceConnectionManager_IgnoranceConnection>>) -> bool;
            inst fn TryParseConnectionMessage(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, userId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, userName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, isConnectionOwner: __il::ByRefMut<bool>, compatibilityVersion: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn WaitForClientShutdown(client: __il::Gc<crate::IgnoranceCore::IgnoranceClient>);
            static fn WaitForServerShutdown(server: __il::Gc<crate::IgnoranceCore::IgnoranceServer>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ITimeProvider_ITaskUtility1(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>) = ".ctor";
            inst fn add_onConnectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_onConnectionConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>);
            inst fn add_onConnectionDisconnectedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>);
            inst fn add_onConnectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn add_onDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn add_onInitializedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_onReceivedDataEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>);
            inst fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_connectionCount() -> i32;
            inst fn get_isConnected() -> bool;
            inst fn get_isConnecting() -> bool;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_isDisconnecting() -> bool;
            inst fn get_isDisposed() -> bool;
            inst fn get_serverUserId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_serverUserName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_onConnectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_onConnectionConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>);
            inst fn remove_onConnectionDisconnectedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>);
            inst fn remove_onConnectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn remove_onDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn remove_onInitializedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_onReceivedDataEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>);
            inst fn set_compatibilityVersion(value: __il::Gc<__il::Il2CppString>);
            inst fn set_serverUserId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_serverUserName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_userId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_userName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_IgnoranceConnectionManager+ConnectToServerParams")]
cordl_type! {
    #[il2cpp("", "IgnoranceConnectionManager/ConnectToServerParams", feature = "IgnoranceConnectionManager+ConnectToServerParams")]
    class IgnoranceConnectionManager_ConnectToServerParams: crate::GlobalNamespace::IgnoranceConnectionManager_IgnoranceConnectionParamsBase {
        fields {
            pub hostName: __il::Gc<__il::Il2CppString>,
            pub port: i32,
            pub serverUserId: __il::Gc<__il::Il2CppString>,
            pub serverUserName: __il::Gc<__il::Il2CppString>,
            pub validateCertificate: bool,
            pub rootCertificatePath: __il::Gc<__il::Il2CppString>,
            pub rootCertificate: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_IgnoranceConnectionManager+ConnectionState")]
cordl_type! {
    #[il2cpp("", "IgnoranceConnectionManager/ConnectionState")]
    enum IgnoranceConnectionManager_ConnectionState: i32 {
        Connected = 1i32,
        Connecting = 0i32,
        Disconnected = 3i32,
        Disconnecting = 2i32,
        Disposed = 4i32,
    }
}
#[cfg(feature = "cordl_class_IgnoranceConnectionManager+IgnoranceConnection")]
cordl_type! {
    #[il2cpp("", "IgnoranceConnectionManager/IgnoranceConnection", feature = "IgnoranceConnectionManager+IgnoranceConnection")]
    class IgnoranceConnectionManager_IgnoranceConnection: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IConnection,
        }
        fields {
            pub _connectionManager: __il::Gc<crate::GlobalNamespace::IgnoranceConnectionManager>,
            pub peerId: u32,
            pub _userId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _userName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _isConnectionOwner_k__BackingField: bool,
            pub _compatibilityVersion_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Disconnect();
            ctor fn New(connectionManager: __il::Gc<crate::GlobalNamespace::IgnoranceConnectionManager>, peerId: u32, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            inst fn Send(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod);
            inst fn _ctor(connectionManager: __il::Gc<crate::GlobalNamespace::IgnoranceConnectionManager>, peerId: u32, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_compatibilityVersion(value: __il::Gc<__il::Il2CppString>);
            inst fn set_isConnectionOwner(value: bool);
            inst fn set_userId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_userName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_IgnoranceConnectionManager+IgnoranceConnectionParamsBase")]
cordl_type! {
    #[il2cpp("", "IgnoranceConnectionManager/IgnoranceConnectionParamsBase", feature = "IgnoranceConnectionManager+IgnoranceConnectionParamsBase")]
    class IgnoranceConnectionManager_IgnoranceConnectionParamsBase: __il::Il2CppObject, contract = IgnoranceConnectionManager_IgnoranceConnectionParamsBase_Methods {
        implements {
            crate::GlobalNamespace::IConnectionInitParams_1<__il::Gc<crate::GlobalNamespace::IgnoranceConnectionManager>>,
        }
        fields {
            pub connectionRequestHandler: __il::Gc<crate::GlobalNamespace::IConnectionRequestHandler>,
            pub useSsl: bool,
            pub userId: __il::Gc<__il::Il2CppString>,
            pub userName: __il::Gc<__il::Il2CppString>,
            pub enableBackgroundSentry: bool,
            pub compatibilityVersion: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_IgnoranceConnectionManager+StartServerParams")]
cordl_type! {
    #[il2cpp("", "IgnoranceConnectionManager/StartServerParams", feature = "IgnoranceConnectionManager+StartServerParams")]
    class IgnoranceConnectionManager_StartServerParams: crate::GlobalNamespace::IgnoranceConnectionManager_IgnoranceConnectionParamsBase {
        fields {
            pub port: i32,
            pub certificatePath: __il::Gc<__il::Il2CppString>,
            pub certificate: __il::Gc<__il::Il2CppString>,
            pub privateKeyPath: __il::Gc<__il::Il2CppString>,
            pub privateKey: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
