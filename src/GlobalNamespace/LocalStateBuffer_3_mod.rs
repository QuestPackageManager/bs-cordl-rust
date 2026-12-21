use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalStateBuffer_3")]
cordl_type! {
    #[il2cpp("", "LocalStateBuffer`3", feature = "LocalStateBuffer_3")]
    class LocalStateBuffer_3<TStateTable, TType, TState>: crate::GlobalNamespace::StateBuffer_3<TStateTable, TType, TState> {
        fields {
            pub _current: crate::GlobalNamespace::StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState>,
            pub _fullStateUpdateFrequency: i64,
            pub _deltaUpdateFrequency: i64,
            pub _sentStateIndex: i32,
            pub _sentDeltaIndex: i32,
            pub _sentStates: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState>>>,
            pub _sentDeltas: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState>>>,
            pub _lastSentSyncStateId: crate::GlobalNamespace::SyncStateId,
        }
        consts {
            kMaxSentDeltas: i32 = 4i32;
            kMaxSentStates: i32 = 4i32;
        }
        methods {
            virtual(4) fn Clear();
            inst fn GetState(_cordl_type: TType) -> TState;
            inst fn MarkDirty();
            ctor fn New(fullStateUpdateFrequency: i64, deltaUpdateFrequency: i64, _cordl_size: i32, interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>, smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>);
            inst fn SetState(_cordl_type: TType, state: TState);
            inst fn SetTime(_cordl_time: i64);
            inst fn TryGetSerializedState(state: __il::ByRefMut<TStateTable>, _cordl_time: __il::ByRefMut<i64>, id: __il::ByRefMut<crate::GlobalNamespace::SyncStateId>) -> bool;
            inst fn TryGetSerializedStateDelta(delta: __il::ByRefMut<TStateTable>, timeOffset: __il::ByRefMut<i32>, baseId: __il::ByRefMut<crate::GlobalNamespace::SyncStateId>) -> bool;
            inst fn _ctor(fullStateUpdateFrequency: i64, deltaUpdateFrequency: i64, _cordl_size: i32, interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>, smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>) = ".ctor";
        }
    }
}
