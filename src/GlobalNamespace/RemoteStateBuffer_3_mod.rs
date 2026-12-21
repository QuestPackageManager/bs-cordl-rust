use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RemoteStateBuffer_3")]
cordl_type! {
    #[il2cpp("", "RemoteStateBuffer`3", feature = "RemoteStateBuffer_3")]
    class RemoteStateBuffer_3<TStateTable, TType, TState>: crate::GlobalNamespace::StateBuffer_3<TStateTable, TType, TState> {
        fields {
            pub _receivedStates: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState>>>,
            pub _receivedDeltas: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState>>>,
            pub _receivedStateIndex: i32,
            pub _receivedStateCount: i32,
            pub _receivedDeltaIndex: i32,
            pub _receivedDeltaCount: i32,
        }
        consts {
            kMaxDeltaQueueSize: i32 = 64i32;
            kMaxStateQueueSize: i32 = 4i32;
        }
        methods {
            virtual(4) fn Clear();
            ctor fn New(_cordl_size: i32, interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>, smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>);
            inst fn ProcessQueue();
            inst fn PushDelta(baseId: crate::GlobalNamespace::SyncStateId, delta: TStateTable, timeOffset: i64);
            inst fn PushState(id: crate::GlobalNamespace::SyncStateId, state: TStateTable, _cordl_time: i64);
            inst fn _ctor(_cordl_size: i32, interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>, smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>) = ".ctor";
        }
    }
}
