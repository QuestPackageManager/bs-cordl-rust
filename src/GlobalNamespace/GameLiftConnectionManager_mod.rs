use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameLiftConnectionManager")]
cordl_type! {
    #[il2cpp("", "GameLiftConnectionManager", feature = "GameLiftConnectionManager")]
    class GameLiftConnectionManager: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IConnectionManager,
            crate::GlobalNamespace::IPollable,
            crate::System::IAsyncDisposable,
            crate::System::IDisposable,
        }
        fields {
            pub _timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>,
            pub _taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>,
            pub _connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>,
            pub _code: __il::Gc<__il::Il2CppString>,
            pub _secret: __il::Gc<__il::Il2CppString>,
            pub _selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub _configuration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub _connectionState: crate::GlobalNamespace::GameLiftConnectionManager_ConnectionState,
            pub _connectionCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _authenticationTokenProviderTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>>>,
            pub _gameLiftPlayerSessionProvider: __il::Gc<crate::BGNet::Core::GameLift::IGameLiftPlayerSessionProvider>,
            pub _connectionRequestHandler: __il::Gc<crate::GlobalNamespace::GameLiftClientConnectionRequestHandler>,
            pub onInitializedEvent: __il::Gc<crate::System::Action>,
            pub onConnectedEvent: __il::Gc<crate::System::Action>,
            pub onDisconnectedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>,
            pub onConnectionFailedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>,
            pub onConnectionConnectedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IConnection>>>,
            pub onConnectionDisconnectedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnection>, crate::GlobalNamespace::DisconnectedReason>>,
            pub onReceivedDataEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::IConnection>, __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, crate::BGNet::Core::DeliveryMethod>>,
        }
        types {
            #[cfg(feature = "GameLiftConnectionManager+ConnectToServerParams")]
            pub ConnectToServerParams = crate::GlobalNamespace::GameLiftConnectionManager_ConnectToServerParams;
            #[cfg(feature = "GameLiftConnectionManager+ConnectionState")]
            pub ConnectionState = crate::GlobalNamespace::GameLiftConnectionManager_ConnectionState;
            #[cfg(feature = "GameLiftConnectionManager+GameLiftConnectionManagerParamsBase")]
            pub GameLiftConnectionManagerParamsBase = crate::GlobalNamespace::GameLiftConnectionManager_GameLiftConnectionManagerParamsBase;
            #[cfg(feature = "GameLiftConnectionManager+StartClientParams")]
            pub StartClientParams = crate::GlobalNamespace::GameLiftConnectionManager_StartClientParams;
        }
        methods {
            inst fn Disconnect(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn DisconnectInternal_ConnectionFailedReason0(connectionFailedReason: crate::GlobalNamespace::ConnectionFailedReason) = "DisconnectInternal";
            inst fn DisconnectInternal_DisconnectedReason_ConnectionFailedReason1(disconnectedReason: crate::GlobalNamespace::DisconnectedReason, connectionFailedReason: crate::GlobalNamespace::ConnectionFailedReason) = "DisconnectInternal";
            inst fn Dispose();
            inst fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            inst fn GameLiftConnectToServer(secret: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GetConnection(index: i32) -> __il::Gc<crate::GlobalNamespace::IConnection>;
            virtual(35) fn GetGameLiftPlayerSessionInfo(authenticationTokenProvider: __il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>, cancellationToken: crate::System::Threading::CancellationToken, secret: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BGNet::Core::GameLift::PlayerSessionInfo>>>;
            inst fn GetPublicServers(onSuccess: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::PublicServerInfo>>>>, onFailure: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration, offset: i32, count: i32);
            inst fn HandleConnectToServerSuccess(playerSessionId: __il::Gc<__il::Il2CppString>, hostName: __il::Gc<__il::Il2CppString>, port: i32, gameSessionId: __il::Gc<__il::Il2CppString>, secret: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration);
            inst fn HandleConnected();
            inst fn HandleConnectionConnected(connection: __il::Gc<crate::GlobalNamespace::IConnection>);
            inst fn HandleConnectionDisconnected(connection: __il::Gc<crate::GlobalNamespace::IConnection>, reason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleConnectionFailed(failedReason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn HandleReceivedData(connection: __il::Gc<crate::GlobalNamespace::IConnection>, reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, deliveryMethod: crate::BGNet::Core::DeliveryMethod);
            inst fn Init<T>(initParams: __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<T>>) -> bool;
            ctor fn New_0();
            ctor fn New_ITimeProvider_ITaskUtility_IConnectionManager1(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>);
            inst fn PollUpdate();
            inst fn SendToAll_IConnection1(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod, excludingConnection: __il::Gc<crate::GlobalNamespace::IConnection>) = "SendToAll";
            inst fn SendToAll_NetDataWriter_DeliveryMethod0(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod) = "SendToAll";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ITimeProvider_ITaskUtility_IConnectionManager1(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>) = ".ctor";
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
            inst fn get_playerSessionId() -> __il::Gc<__il::Il2CppString>;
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
#[cfg(feature = "cordl_class_GameLiftConnectionManager+ConnectToServerParams")]
cordl_type! {
    #[il2cpp("", "GameLiftConnectionManager/ConnectToServerParams", feature = "GameLiftConnectionManager+ConnectToServerParams")]
    class GameLiftConnectionManager_ConnectToServerParams: crate::GlobalNamespace::GameLiftConnectionManager_GameLiftConnectionManagerParamsBase {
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
#[cfg(feature = "cordl_class_GameLiftConnectionManager+ConnectionState")]
cordl_type! {
    #[il2cpp("", "GameLiftConnectionManager/ConnectionState")]
    enum GameLiftConnectionManager_ConnectionState: i32 {
        Connected = 2i32,
        Connecting = 1i32,
        Disconnecting = 3i32,
        Unconnected = 0i32,
    }
}
#[cfg(feature = "cordl_class_GameLiftConnectionManager+GameLiftConnectionManagerParamsBase")]
cordl_type! {
    #[il2cpp("", "GameLiftConnectionManager/GameLiftConnectionManagerParamsBase", feature = "GameLiftConnectionManager+GameLiftConnectionManagerParamsBase")]
    class GameLiftConnectionManager_GameLiftConnectionManagerParamsBase: __il::Il2CppObject, contract = GameLiftConnectionManager_GameLiftConnectionManagerParamsBase_Methods {
        implements {
            crate::GlobalNamespace::IConnectionInitParams_1<__il::Gc<crate::GlobalNamespace::GameLiftConnectionManager>>,
        }
        fields {
            pub authenticationTokenProviderTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>>>,
            pub gameLiftPlayerSessionProvider: __il::Gc<crate::BGNet::Core::GameLift::IGameLiftPlayerSessionProvider>,
            pub selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub configuration: crate::GlobalNamespace::GameplayServerConfiguration,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameLiftConnectionManager+StartClientParams")]
cordl_type! {
    #[il2cpp("", "GameLiftConnectionManager/StartClientParams", feature = "GameLiftConnectionManager+StartClientParams")]
    class GameLiftConnectionManager_StartClientParams: crate::GlobalNamespace::GameLiftConnectionManager_GameLiftConnectionManagerParamsBase {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
