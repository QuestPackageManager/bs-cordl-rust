use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalServerConnectionManager")]
cordl_type! {
    #[il2cpp("", "LocalServerConnectionManager", feature = "LocalServerConnectionManager")]
    class LocalServerConnectionManager: __il::Il2CppObject {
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
            pub _connectionState: crate::GlobalNamespace::LocalServerConnectionManager_ConnectionState,
            pub _connectionRequestHandler: __il::Gc<crate::GlobalNamespace::LocalServerConnectionRequestHandler>,
            pub _connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>,
            pub _connectionCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _code: __il::Gc<__il::Il2CppString>,
            pub _secret: __il::Gc<__il::Il2CppString>,
            pub _selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub _configuration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub _authenticationTokenProviderTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>>>,
        }
        types {
            #[cfg(feature = "LocalServerConnectionManager+ConnectionState")]
            pub ConnectionState = crate::GlobalNamespace::LocalServerConnectionManager_ConnectionState;
            #[cfg(feature = "LocalServerConnectionManager+LocalServerConnectionManagerConnectToServerParams")]
            pub LocalServerConnectionManagerConnectToServerParams = crate::GlobalNamespace::LocalServerConnectionManager_LocalServerConnectionManagerConnectToServerParams;
            #[cfg(feature = "LocalServerConnectionManager+LocalServerConnectionManagerParamsBase")]
            pub LocalServerConnectionManagerParamsBase = crate::GlobalNamespace::LocalServerConnectionManager_LocalServerConnectionManagerParamsBase;
            #[cfg(feature = "LocalServerConnectionManager+LocalServerConnectionManagerStartClientParams")]
            pub LocalServerConnectionManagerStartClientParams = crate::GlobalNamespace::LocalServerConnectionManager_LocalServerConnectionManagerStartClientParams;
        }
        methods {
            inst fn ConnectToLocalServer(secret: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>, configuration: crate::GlobalNamespace::GameplayServerConfiguration, mask: crate::GlobalNamespace::BeatmapLevelSelectionMask, port: i32);
            inst fn Disconnect(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn Dispose();
            inst fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            inst fn GetConnection(index: i32) -> __il::Gc<crate::GlobalNamespace::IConnection>;
            inst fn GetPlayerSessionInfo() -> __il::Gc<crate::BGNet::Core::GameLift::PlayerSessionInfo>;
            inst fn GetPublicServers(onSuccess: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::PublicServerInfo>>>>, onFailure: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration, offset: i32, count: i32);
            inst fn HandleConnectToServerSuccess(playerSessionId: __il::Gc<__il::Il2CppString>, hostName: __il::Gc<__il::Il2CppString>, port: i32, gameSessionId: __il::Gc<__il::Il2CppString>, secret: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration);
            inst fn HandleConnected();
            inst fn HandleReceivedData(connection: __il::Gc<crate::GlobalNamespace::IConnection>, reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, deliveryMethod: crate::BGNet::Core::DeliveryMethod);
            inst fn HandleServerConnectionConnected(connection: __il::Gc<crate::GlobalNamespace::IConnection>);
            inst fn HandleServerConnectionDisconnected(connection: __il::Gc<crate::GlobalNamespace::IConnection>, reason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleServerConnectionFailed(failedReason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn Init<T>(initParams: __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<T>>) -> bool;
            inst fn Log(log: __il::Gc<__il::Il2CppString>);
            ctor fn New_0();
            ctor fn New_IConnectionManager1(connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>);
            inst fn PollUpdate();
            inst fn SendToAll_IConnection1(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod, excludingConnection: __il::Gc<crate::GlobalNamespace::IConnection>) = "SendToAll";
            inst fn SendToAll_NetDataWriter_DeliveryMethod0(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod) = "SendToAll";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IConnectionManager1(connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>) = ".ctor";
            inst fn add_onConnectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_onConnectionConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>);
            inst fn add_onConnectionDisconnectedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>);
            inst fn add_onConnectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn add_onDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn add_onInitializedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_onReceivedDataEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>);
            inst fn get_code() -> __il::Gc<__il::Il2CppString>;
            inst fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            inst fn get_connectionCount() -> i32;
            inst fn get_isConnected() -> bool;
            inst fn get_isConnecting() -> bool;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_isDisconnecting() -> bool;
            inst fn get_isDisposed() -> bool;
            inst fn get_secret() -> __il::Gc<__il::Il2CppString>;
            inst fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_onConnectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_onConnectionConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>);
            inst fn remove_onConnectionDisconnectedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>);
            inst fn remove_onConnectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn remove_onDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn remove_onInitializedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_onReceivedDataEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>);
        }
    }
}
#[cfg(feature = "cordl_class_LocalServerConnectionManager+ConnectionState")]
cordl_type! {
    #[il2cpp("", "LocalServerConnectionManager/ConnectionState")]
    enum LocalServerConnectionManager_ConnectionState: i32 {
        Connected = 2i32,
        Connecting = 1i32,
        Disconnecting = 3i32,
        Unconnected = 0i32,
    }
}
#[cfg(
    feature = "cordl_class_LocalServerConnectionManager+LocalServerConnectionManagerConnectToServerParams"
)]
cordl_type! {
    #[il2cpp("", "LocalServerConnectionManager/LocalServerConnectionManagerConnectToServerParams", feature = "LocalServerConnectionManager+LocalServerConnectionManagerConnectToServerParams")]
    class LocalServerConnectionManager_LocalServerConnectionManagerConnectToServerParams: crate::GlobalNamespace::LocalServerConnectionManager_LocalServerConnectionManagerParamsBase {
        fields {
            pub port: i32,
            pub secret: __il::Gc<__il::Il2CppString>,
            pub code: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LocalServerConnectionManager+LocalServerConnectionManagerParamsBase")]
cordl_type! {
    #[il2cpp("", "LocalServerConnectionManager/LocalServerConnectionManagerParamsBase", feature = "LocalServerConnectionManager+LocalServerConnectionManagerParamsBase")]
    class LocalServerConnectionManager_LocalServerConnectionManagerParamsBase: __il::Il2CppObject, contract = LocalServerConnectionManager_LocalServerConnectionManagerParamsBase_Methods {
        implements {
            crate::GlobalNamespace::IConnectionInitParams_1<__il::Gc<crate::GlobalNamespace::LocalServerConnectionManager>>,
        }
        fields {
            pub selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub configuration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub authenticationTokenProviderTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_LocalServerConnectionManager+LocalServerConnectionManagerStartClientParams"
)]
cordl_type! {
    #[il2cpp("", "LocalServerConnectionManager/LocalServerConnectionManagerStartClientParams", feature = "LocalServerConnectionManager+LocalServerConnectionManagerStartClientParams")]
    class LocalServerConnectionManager_LocalServerConnectionManagerStartClientParams: crate::GlobalNamespace::LocalServerConnectionManager_LocalServerConnectionManagerParamsBase {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
