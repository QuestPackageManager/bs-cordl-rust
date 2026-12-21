use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalMultiplayerSyncState_3")]
cordl_type! {
    #[il2cpp("", "LocalMultiplayerSyncState`3", feature = "LocalMultiplayerSyncState_3")]
    class LocalMultiplayerSyncState_3<TStateTable, TType, TState>: crate::GlobalNamespace::MultiplayerSyncState_3<TStateTable, TType, TState> {
        fields {
            pub _player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _stateBuffer: __il::Gc<crate::GlobalNamespace::LocalStateBuffer_3<TStateTable, TType, TState>>,
        }
        methods {
            inst fn GetState(_cordl_type: TType) -> TState;
            ctor fn New(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, fullStateUpdateFrequency: i64, deltaUpdateFrequency: i64, _cordl_size: i32, interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>, smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>);
            inst fn SetCurrentTime(_cordl_time: i64);
            inst fn SetDirty();
            virtual(7) fn SetState(_cordl_type: TType, state: TState);
            inst fn TryGetSerializedState<T>(pool: __il::Gc<crate::GlobalNamespace::IPacketPool_1<T>>, serializable: __il::ByRefMut<T>) -> bool;
            inst fn TryGetSerializedStateDelta<T>(pool: __il::Gc<crate::GlobalNamespace::IPacketPool_1<T>>, serializable: __il::ByRefMut<T>) -> bool;
            inst fn _ctor(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, fullStateUpdateFrequency: i64, deltaUpdateFrequency: i64, _cordl_size: i32, interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>, smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>) = ".ctor";
            inst fn get_Item(t: TType) -> TState;
            virtual(5) fn get_player() -> __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>;
            virtual(4) fn get_stateBuffer() -> __il::Gc<crate::GlobalNamespace::StateBuffer_3<TStateTable, TType, TState>>;
            inst fn set_Item(t: TType, value: TState);
        }
    }
}
