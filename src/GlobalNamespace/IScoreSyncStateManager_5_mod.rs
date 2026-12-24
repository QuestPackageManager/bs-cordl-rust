use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IScoreSyncStateManager_5")]
cordl_type! {
    #[il2cpp("", "IScoreSyncStateManager`5", feature = "IScoreSyncStateManager_5")]
    interface IScoreSyncStateManager_5<TStateTable, TType, TState, TSerializable, TDeltaSerializable>, contract = IScoreSyncStateManager_5_Methods {
        methods {
            virtual(4) fn GetSyncState(i: i32) -> __il::Gc<crate::GlobalNamespace::MultiplayerSyncState_3<TStateTable, TType, TState>>;
            virtual(3) fn GetSyncStateForPlayer(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>) -> __il::Gc<crate::GlobalNamespace::MultiplayerSyncState_3<TStateTable, TType, TState>>;
            virtual(1) fn get_connectedPlayerCount() -> i32;
            virtual(2) fn get_localState() -> __il::Gc<crate::GlobalNamespace::LocalMultiplayerSyncState_3<TStateTable, TType, TState>>;
            virtual(0) fn get_syncTime() -> i64;
        }
    }
}
