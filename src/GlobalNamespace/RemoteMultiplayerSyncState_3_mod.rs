use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RemoteMultiplayerSyncState_3")]
cordl_type! {
    #[il2cpp("", "RemoteMultiplayerSyncState`3", feature = "RemoteMultiplayerSyncState_3")]
    class RemoteMultiplayerSyncState_3<TStateTable, TType, TState>: crate::GlobalNamespace::MultiplayerSyncState_3<TStateTable, TType, TState> {
        fields {
            pub _player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _stateBuffer: __il::Gc<crate::GlobalNamespace::RemoteStateBuffer_3<TStateTable, TType, TState>>,
        }
        methods {
            ctor fn New(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, _cordl_size: i32, interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>, smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>);
            inst fn UpdateDelta<T>(serializable: T);
            inst fn UpdateState<T>(serializable: T);
            inst fn _ctor(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, _cordl_size: i32, interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>, smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>) = ".ctor";
            virtual(5) fn get_player() -> __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>;
            virtual(4) fn get_stateBuffer() -> __il::Gc<crate::GlobalNamespace::StateBuffer_3<TStateTable, TType, TState>>;
        }
    }
}
