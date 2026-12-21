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
    class OVRTaskBuilder_1_PooledStateMachine<T>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub Task: crate::System::Nullable_1<crate::GlobalNamespace::OVRTask_1<T>>,
            pub MoveNext: __il::Gc<crate::System::Action>,
        }
        methods {
            virtual(5) fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTaskBuilder_1+PooledStateMachine_1")]
cordl_type! {
    #[il2cpp("", "OVRTaskBuilder`1/PooledStateMachine`1", feature = "OVRTaskBuilder_1+PooledStateMachine_1")]
    class OVRTaskBuilder_1_PooledStateMachine_1<T, TStateMachine>: crate::GlobalNamespace::OVRTaskBuilder_1_PooledStateMachine<T> {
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
