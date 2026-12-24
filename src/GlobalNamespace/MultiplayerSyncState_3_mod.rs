use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerSyncState_3")]
cordl_type! {
    #[il2cpp("", "MultiplayerSyncState`3", feature = "MultiplayerSyncState_3")]
    class MultiplayerSyncState_3<TStateTable, TType, TState>: __il::Il2CppObject, contract = MultiplayerSyncState_3_Methods {
        methods {
            inst fn ClearBufferedStates();
            inst fn GetLatestState(_cordl_type: TType) -> TState;
            inst fn GetLatestTime() -> i64;
            virtual(6) fn GetState(_cordl_type: TType, _cordl_time: i64) -> TState;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(5) fn get_player() -> __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>;
            abstract(4) fn get_stateBuffer() -> __il::Gc<crate::GlobalNamespace::StateBuffer_3<TStateTable, TType, TState>>;
        }
    }
}
