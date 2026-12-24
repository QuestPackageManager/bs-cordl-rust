use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerSyncStateManager_5")]
cordl_type! {
    #[il2cpp("", "MultiplayerSyncStateManager`5", feature = "MultiplayerSyncStateManager_5")]
    class MultiplayerSyncStateManager_5<TStateTable, TType, TState, TSerializable, TDeltaSerializable>: crate::UnityEngine::MonoBehaviour, contract = MultiplayerSyncStateManager_5_Methods, marker = UnityObject {
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _localState: __il::Gc<crate::GlobalNamespace::LocalMultiplayerSyncState_3<TStateTable, TType, TState>>,
            pub _connectedPlayerStates: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::RemoteMultiplayerSyncState_3<TStateTable, TType, TState>>>>,
            pub _disconnectedPlayerStates: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::RemoteMultiplayerSyncState_3<TStateTable, TType, TState>>>>,
        }
        methods {
            inst fn ClearBufferedStates();
            inst fn GetDisconnectedSyncState(i: i32) -> __il::Gc<crate::GlobalNamespace::MultiplayerSyncState_3<TStateTable, TType, TState>>;
            inst fn GetSyncState(i: i32) -> __il::Gc<crate::GlobalNamespace::MultiplayerSyncState_3<TStateTable, TType, TState>>;
            inst fn GetSyncStateForPlayer(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>) -> __il::Gc<crate::GlobalNamespace::MultiplayerSyncState_3<TStateTable, TType, TState>>;
            inst fn HandlePlayerConnected(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn HandlePlayerDisconnected(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandleSyncDeltaPacket(packet: TDeltaSerializable, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandleSyncPacket(packet: TSerializable, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            abstract(15) fn Interpolate(a: TState, timeA: i64, b: TState, timeB: i64, _cordl_time: i64) -> TState;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            virtual(16) fn Smooth(a: TState, b: TState, smoooth: f32) -> TState;
            inst fn Start();
            inst fn TryCreateLocalState();
            inst fn _ctor() = ".ctor";
            inst fn get_connectedPlayerCount() -> i32;
            abstract(14) fn get_deltaMessageType() -> crate::GlobalNamespace::NetworkMessageType;
            abstract(12) fn get_deltaSerializablePool() -> __il::Gc<crate::GlobalNamespace::IPacketPool_1<TDeltaSerializable>>;
            abstract(7) fn get_deltaUpdateFrequencyMs() -> i64;
            inst fn get_disconnectedPlayerCount() -> i32;
            abstract(8) fn get_fullStateUpdateFrequencyMs() -> i64;
            abstract(9) fn get_localBufferSize() -> i32;
            inst fn get_localState() -> __il::Gc<crate::GlobalNamespace::LocalMultiplayerSyncState_3<TStateTable, TType, TState>>;
            abstract(13) fn get_messageType() -> crate::GlobalNamespace::NetworkMessageType;
            inst fn get_multiplayerSessionManager() -> __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>;
            abstract(10) fn get_remoteBufferSize() -> i32;
            abstract(11) fn get_serializablePool() -> __il::Gc<crate::GlobalNamespace::IPacketPool_1<TSerializable>>;
            virtual(6) fn get_syncTime() -> i64;
        }
    }
}
