use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerInstance")]
cordl_type! {
    #[il2cpp("", "MockPlayerInstance", feature = "MockPlayerInstance")]
    class MockPlayerInstance: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IStandaloneMonobehavior,
            crate::System::IDisposable,
        }
        fields {
            pub _id: __il::Gc<__il::Il2CppString>,
            pub _userId: __il::Gc<__il::Il2CppString>,
            pub _userName: __il::Gc<__il::Il2CppString>,
            pub _disconnectedReason_k__BackingField: crate::System::Nullable_1<crate::GlobalNamespace::DisconnectedReason>,
            pub _connectionFailedReason_k__BackingField: crate::System::Nullable_1<crate::GlobalNamespace::ConnectionFailedReason>,
            pub _timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>,
            pub _taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::BeatSaberMultiplayerSessionManager>,
            pub _connectedPlayerManager: __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>,
            pub _menuRpcManager: __il::Gc<crate::GlobalNamespace::MenuRpcManager>,
            pub _fsm: __il::Gc<crate::GlobalNamespace::MockPlayerFiniteStateMachine>,
            pub _gameplayPoseGenerator: __il::Gc<crate::GlobalNamespace::MockPlayerGamePoseGeneratorAI>,
        }
        types {
            #[cfg(feature = "MockPlayerInstance+FsmTickRunnable")]
            pub FsmTickRunnable = crate::GlobalNamespace::MockPlayerInstance_FsmTickRunnable;
        }
        methods {
            inst fn ConnectToServer<T>(connectionInitParams: __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<T>>);
            inst fn Dispose();
            inst fn DisposeAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn HandleConnectionFailedEvent(reason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn HandleDisconnectedEvent(reason: crate::GlobalNamespace::DisconnectedReason);
            ctor fn New(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, beatmapDataProvider: __il::Gc<crate::GlobalNamespace::IMockBeatmapDataProvider>, connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>);
            inst fn RunAsync(runner: __il::Gc<crate::GlobalNamespace::IStandaloneThreadRunner>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Stop();
            inst fn Tick();
            inst fn WhenReady(action: __il::Gc<crate::System::Action>);
            inst fn WhenReadyAsync(action: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _DisposeAsync_b__34_0() -> __il::Gc<crate::System::Threading::Tasks::Task> = "<DisposeAsync>b__34_0";
            inst fn _ctor(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, beatmapDataProvider: __il::Gc<crate::GlobalNamespace::IMockBeatmapDataProvider>, connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>) = ".ctor";
            inst fn get_connectionFailedReason() -> crate::System::Nullable_1<crate::GlobalNamespace::ConnectionFailedReason>;
            inst fn get_disconnectedReason() -> crate::System::Nullable_1<crate::GlobalNamespace::DisconnectedReason>;
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_connectionFailedReason(value: crate::System::Nullable_1<crate::GlobalNamespace::ConnectionFailedReason>);
            inst fn set_disconnectedReason(value: crate::System::Nullable_1<crate::GlobalNamespace::DisconnectedReason>);
        }
    }
}
#[cfg(feature = "cordl_class_MockPlayerInstance+FsmTickRunnable")]
cordl_type! {
    #[il2cpp("", "MockPlayerInstance/FsmTickRunnable", feature = "MockPlayerInstance+FsmTickRunnable")]
    class MockPlayerInstance_FsmTickRunnable: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IStandaloneThreadRunnable,
            crate::System::IDisposable,
        }
        fields {
            pub _instance: __il::Gc<crate::GlobalNamespace::MockPlayerInstance>,
            pub _cancellationToken: crate::System::Threading::CancellationToken,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(instance: __il::Gc<crate::GlobalNamespace::MockPlayerInstance>, cancellationToken: crate::System::Threading::CancellationToken);
            inst fn _ctor(instance: __il::Gc<crate::GlobalNamespace::MockPlayerInstance>, cancellationToken: crate::System::Threading::CancellationToken) = ".ctor";
        }
    }
}
