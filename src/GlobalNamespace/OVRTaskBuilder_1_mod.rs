use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTaskBuilder_1")]
cordl_type! {
    #[il2cpp("", "OVRTaskBuilder`1", feature = "OVRTaskBuilder_1")]
    struct OVRTaskBuilder_1<T> {
        fields {
            pub _pooledStateMachine: __il::Gc<crate::GlobalNamespace::OVRTaskBuilder_1_PooledStateMachine<T>>,
            pub _task: crate::System::Nullable_1<crate::GlobalNamespace::OVRTask_1<T>>,
        }
        types {
            #[cfg(feature = "OVRTaskBuilder_1+PooledStateMachine")]
            pub PooledStateMachine = crate::GlobalNamespace::OVRTaskBuilder_1_PooledStateMachine<T>;
            #[cfg(feature = "OVRTaskBuilder_1+PooledStateMachine_1")]
            pub PooledStateMachine_1<TStateMachine> = crate::GlobalNamespace::OVRTaskBuilder_1_PooledStateMachine_1<T, TStateMachine>;
        }
        methods {
            inst fn AwaitOnCompleted<TAwaiter, TStateMachine>(awaiter: __il::ByRefMut<TAwaiter>, stateMachine: __il::ByRefMut<TStateMachine>);
            inst fn AwaitUnsafeOnCompleted<TAwaiter, TStateMachine>(awaiter: __il::ByRefMut<TAwaiter>, stateMachine: __il::ByRefMut<TStateMachine>);
            static fn Create() -> crate::GlobalNamespace::OVRTaskBuilder_1<T>;
            inst fn GetPooledStateMachine<TStateMachine>() -> __il::Gc<crate::GlobalNamespace::OVRTaskBuilder_1_PooledStateMachine<T>>;
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetResult(result: T);
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
            inst fn Start<TStateMachine>(stateMachine: __il::ByRefMut<TStateMachine>);
            inst fn get_Task() -> crate::GlobalNamespace::OVRTask_1<T>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTaskBuilder_1+PooledStateMachine")]
cordl_type! {
    #[il2cpp("", "OVRTaskBuilder`1/PooledStateMachine", feature = "OVRTaskBuilder_1+PooledStateMachine")]
    class OVRTaskBuilder_1_PooledStateMachine<T>: __il::Il2CppObject, contract = OVRTaskBuilder_1_PooledStateMachine_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub Task: crate::System::Nullable_1<crate::GlobalNamespace::OVRTask_1<T>>,
            pub MoveNext: __il::Gc<crate::System::Action>,
        }
        methods {
            abstract(5) fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
// The parent, `crate::GlobalNamespace::OVRTaskBuilder_1_PooledStateMachine<T>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_OVRTaskBuilder_1+PooledStateMachine_1")]
cordl_type! {
    #[il2cpp("", "OVRTaskBuilder`1/PooledStateMachine`1", feature = "OVRTaskBuilder_1+PooledStateMachine_1")]
    class OVRTaskBuilder_1_PooledStateMachine_1<T, TStateMachine>: crate::GlobalNamespace::OVRTaskBuilder_1_PooledStateMachine<T>, parent_fields = 0x10 {
        __cordl_parent_Task: crate::System::Nullable_1<crate::GlobalNamespace::OVRTask_1<T>>,
        __cordl_parent_MoveNext: __il::Gc<crate::System::Action>,
    } {
        implements {
            crate::GlobalNamespace::OVRObjectPool_IPoolObject,
        }
        fields {
            pub StateMachine: TStateMachine,
        }
        methods {
            virtual(5) fn Dispose();
            inst fn ExecuteMoveNext();
            static fn Get() -> __il::Gc<crate::GlobalNamespace::OVRTaskBuilder_1_PooledStateMachine_1<T, TStateMachine>>;
            ctor fn New();
            inst fn OVRObjectPool_IPoolObject_OnGet() = "OVRObjectPool.IPoolObject.OnGet";
            inst fn OVRObjectPool_IPoolObject_OnReturn() = "OVRObjectPool.IPoolObject.OnReturn";
            inst fn _ctor() = ".ctor";
        }
    }
}
