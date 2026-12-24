use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StateBuffer_3")]
cordl_type! {
    #[il2cpp("", "StateBuffer`3", feature = "StateBuffer_3")]
    class StateBuffer_3<TStateTable, TType, TState>: __il::Il2CppObject, contract = StateBuffer_3_Methods {
        fields {
            pub _currentIndex: i32,
            pub _buffer: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState>>>,
            pub _interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>,
            pub _smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>,
        }
        types {
            #[cfg(feature = "StateBuffer_3+InterpolationDelegate")]
            pub InterpolationDelegate = crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>;
            #[cfg(feature = "StateBuffer_3+SmoothingDelegate")]
            pub SmoothingDelegate = crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>;
            #[cfg(feature = "StateBuffer_3+TimestampedStateTable")]
            pub TimestampedStateTable = crate::GlobalNamespace::StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState>;
        }
        methods {
            virtual(4) fn Clear();
            inst fn GetLatestState(_cordl_type: TType) -> TState;
            inst fn GetLatestTime() -> i64;
            inst fn GetPreviousIndex(offset: i32) -> i32;
            inst fn GetState(_cordl_type: TType, _cordl_time: i64) -> TState;
            inst fn InsertState(state: __il::ByRef<TStateTable>, _cordl_time: i64);
            ctor fn New(_cordl_size: i32, interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>, smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>);
            inst fn _ctor(_cordl_size: i32, interpolator: __il::Gc<crate::GlobalNamespace::StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>>, smoother: __il::Gc<crate::GlobalNamespace::StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_StateBuffer_3+InterpolationDelegate")]
cordl_type! {
    #[il2cpp("", "StateBuffer`3/InterpolationDelegate", feature = "StateBuffer_3+InterpolationDelegate")]
    class StateBuffer_3_InterpolationDelegate<TStateTable, TType, TState>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(a: TState, timeA: i64, b: TState, timeB: i64, _cordl_time: i64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> TState;
            virtual(13) fn Invoke(a: TState, timeA: i64, b: TState, timeB: i64, _cordl_time: i64) -> TState;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_StateBuffer_3+SmoothingDelegate")]
cordl_type! {
    #[il2cpp("", "StateBuffer`3/SmoothingDelegate", feature = "StateBuffer_3+SmoothingDelegate")]
    class StateBuffer_3_SmoothingDelegate<TStateTable, TType, TState>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(a: TState, b: TState, smooth: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> TState;
            virtual(13) fn Invoke(a: TState, b: TState, smooth: f32) -> TState;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_StateBuffer_3+TimestampedStateTable")]
cordl_type! {
    #[il2cpp("", "StateBuffer`3/TimestampedStateTable", feature = "StateBuffer_3+TimestampedStateTable")]
    struct StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState> {
        implements {
            crate::GlobalNamespace::IEquatableByReference_1<crate::GlobalNamespace::StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState>>,
        }
        fields {
            pub isValid: bool,
            pub id: crate::GlobalNamespace::SyncStateId,
            pub _cordl_time: i64,
            pub state: TStateTable,
        }
        methods {
            inst fn Equals(other: __il::ByRef<crate::GlobalNamespace::StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState>>) -> bool;
            inst fn IEquatableByReference_StateBuffer_TStateTable_TType_TState__TimestampedStateTable__Equals(other: __il::ByRef<crate::GlobalNamespace::StateBuffer_3_TimestampedStateTable<TStateTable, TType, TState>>) -> bool = "IEquatableByReference<StateBuffer<TStateTable,TType,TState>.TimestampedStateTable>.Equals";
            inst fn _ctor_SyncStateId_i64_TStateTable0(id: crate::GlobalNamespace::SyncStateId, _cordl_time: i64, state: TStateTable) = ".ctor";
            inst fn _ctor_i64_TStateTable1(_cordl_time: i64, state: TStateTable) = ".ctor";
        }
    }
}
