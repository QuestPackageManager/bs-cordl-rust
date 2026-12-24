use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Awaitable")]
cordl_type! {
    #[il2cpp("UnityEngine", "Awaitable", feature = "UnityEngine+Awaitable")]
    class Awaitable: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _spinLock: crate::System::Threading::SpinLock,
            pub _handle: crate::UnityEngine::Awaitable_AwaitableHandle,
            pub _exceptionToRethrow: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>,
            pub _managedAwaitableDone: bool,
            pub _completionThreadAffinity: crate::UnityEngine::Awaitable_AwaiterCompletionThreadAffinity,
            pub _continuation: __il::Gc<crate::System::Action>,
            pub _cancelTokenRegistration: crate::System::Nullable_1<crate::System::Threading::CancellationTokenRegistration>,
            pub _managedCompletionQueue: __il::Gc<crate::UnityEngine::Awaitable_DoubleBufferedAwaitableList>,
        }
        types {
            #[cfg(feature = "UnityEngine+Awaitable+AwaitableAndFrameIndex")]
            pub AwaitableAndFrameIndex = crate::UnityEngine::Awaitable_AwaitableAndFrameIndex;
            #[cfg(feature = "UnityEngine+Awaitable+AwaitableAsyncMethodBuilder")]
            pub AwaitableAsyncMethodBuilder = crate::UnityEngine::Awaitable_AwaitableAsyncMethodBuilder;
            #[cfg(feature = "UnityEngine+Awaitable+AwaitableAsyncMethodBuilder_1")]
            pub AwaitableAsyncMethodBuilder_1<T> = crate::UnityEngine::Awaitable_AwaitableAsyncMethodBuilder_1<T>;
            #[cfg(feature = "UnityEngine+Awaitable+AwaitableHandle")]
            pub AwaitableHandle = crate::UnityEngine::Awaitable_AwaitableHandle;
            #[cfg(feature = "UnityEngine+Awaitable+AwaiterCompletionThreadAffinity")]
            pub AwaiterCompletionThreadAffinity = crate::UnityEngine::Awaitable_AwaiterCompletionThreadAffinity;
            #[cfg(feature = "UnityEngine+Awaitable+DoubleBufferedAwaitableList")]
            pub DoubleBufferedAwaitableList = crate::UnityEngine::Awaitable_DoubleBufferedAwaitableList;
        }
        methods {
            inst fn CheckPointerValidity() -> crate::UnityEngine::Awaitable_AwaitableHandle;
            static fn DoRunContinuationOnSynchonizationContext(continuation: __il::Gc<__il::Il2CppObject>);
            static fn IsNativeAwaitableCompleted(nativeAwaitable: crate::System::IntPtr) -> i32;
            static fn MatchCompletionThreadAffinity(awaiterCompletionThreadAffinity: crate::UnityEngine::Awaitable_AwaiterCompletionThreadAffinity) -> bool;
            ctor fn New();
            static fn NewManagedAwaitable() -> __il::Gc<crate::UnityEngine::Awaitable>;
            static fn OnDelayedCallManagerCleared();
            static fn OnEndOfFrame();
            static fn OnUpdate();
            inst fn PropagateExceptionAndRelease();
            inst fn RaiseManagedCompletion_1() = "RaiseManagedCompletion";
            inst fn RaiseManagedCompletion_Exception0(exception: __il::Gc<crate::System::Exception>) = "RaiseManagedCompletion";
            static fn ReleaseNativeAwaitable(nativeAwaitable: crate::System::IntPtr);
            inst fn RunContinuation();
            inst fn RunOrScheduleContinuation(awaiterCompletionThreadAffinity: crate::UnityEngine::Awaitable_AwaiterCompletionThreadAffinity, continuation: __il::Gc<crate::System::Action>);
            inst fn SetExceptionFromNative(ex: __il::Gc<crate::System::Exception>);
            static fn SetSynchronizationContext(synchronizationContext: __il::Gc<crate::UnityEngine::UnitySynchronizationContext>);
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor() = ".ctor";
            inst fn get_IsCompleted() -> bool;
            inst fn get_IsCompletedNoLock() -> bool;
            inst fn get_IsDettachedOrCompleted() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Awaitable+AwaitableAndFrameIndex")]
cordl_type! {
    #[il2cpp("UnityEngine", "Awaitable/AwaitableAndFrameIndex", feature = "UnityEngine+Awaitable+AwaitableAndFrameIndex")]
    struct Awaitable_AwaitableAndFrameIndex {
        fields {
            pub _Awaitable_k__BackingField: __il::Gc<crate::UnityEngine::Awaitable>,
            pub _FrameIndex_k__BackingField: i32,
        }
        methods {
            inst fn get_Awaitable() -> __il::Gc<crate::UnityEngine::Awaitable>;
            inst fn get_FrameIndex() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Awaitable+AwaitableAsyncMethodBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine", "Awaitable/AwaitableAsyncMethodBuilder", feature = "UnityEngine+Awaitable+AwaitableAsyncMethodBuilder")]
    struct Awaitable_AwaitableAsyncMethodBuilder {
        fields {
            pub _stateMachineBox: __il::Gc<crate::UnityEngine::Awaitable_AwaitableAsyncMethodBuilder_IStateMachineBox>,
            pub _resultingCoroutine: __il::Gc<crate::UnityEngine::Awaitable>,
        }
        types {
            #[cfg(feature = "UnityEngine+Awaitable+AwaitableAsyncMethodBuilder+IStateMachineBox")]
            IStateMachineBox = crate::UnityEngine::Awaitable_AwaitableAsyncMethodBuilder_IStateMachineBox;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Awaitable+AwaitableAsyncMethodBuilder_1")]
cordl_type! {
    #[il2cpp("UnityEngine", "Awaitable/AwaitableAsyncMethodBuilder`1", feature = "UnityEngine+Awaitable+AwaitableAsyncMethodBuilder_1")]
    struct Awaitable_AwaitableAsyncMethodBuilder_1<T> {
        fields {
            pub _stateMachineBox: __il::Gc<crate::UnityEngine::Awaitable_AwaitableAsyncMethodBuilder_1_IStateMachineBox<T>>,
            pub _resultingCoroutine: __il::Gc<crate::UnityEngine::Awaitable_1<T>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Awaitable+AwaitableAsyncMethodBuilder_1+IStateMachineBox")]
            IStateMachineBox = crate::UnityEngine::Awaitable_AwaitableAsyncMethodBuilder_1_IStateMachineBox<T>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Awaitable+AwaitableAsyncMethodBuilder_1+IStateMachineBox")]
cordl_type! {
    #[il2cpp("UnityEngine", "Awaitable/AwaitableAsyncMethodBuilder`1/IStateMachineBox", feature = "UnityEngine+Awaitable+AwaitableAsyncMethodBuilder_1+IStateMachineBox")]
    interface Awaitable_AwaitableAsyncMethodBuilder_1_IStateMachineBox<T>, contract = Awaitable_AwaitableAsyncMethodBuilder_1_IStateMachineBox_Methods {
        implements {
            crate::System::IDisposable,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Awaitable+AwaitableAsyncMethodBuilder+IStateMachineBox")]
cordl_type! {
    #[il2cpp("UnityEngine", "Awaitable/AwaitableAsyncMethodBuilder/IStateMachineBox", feature = "UnityEngine+Awaitable+AwaitableAsyncMethodBuilder+IStateMachineBox")]
    interface Awaitable_AwaitableAsyncMethodBuilder_IStateMachineBox, contract = Awaitable_AwaitableAsyncMethodBuilder_IStateMachineBox_Methods {
        implements {
            crate::System::IDisposable,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Awaitable+AwaitableHandle")]
cordl_type! {
    #[il2cpp("UnityEngine", "Awaitable/AwaitableHandle", feature = "UnityEngine+Awaitable+AwaitableHandle")]
    struct Awaitable_AwaitableHandle {
        fields {
            pub _handle: crate::System::IntPtr,
        }
        methods {
            inst fn _ctor(handle: crate::System::IntPtr) = ".ctor";
            inst fn get_IsManaged() -> bool;
            inst fn get_IsNull() -> bool;
            static fn op_Implicit(handle: crate::UnityEngine::Awaitable_AwaitableHandle) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Awaitable+AwaiterCompletionThreadAffinity")]
cordl_type! {
    #[il2cpp("UnityEngine", "Awaitable/AwaiterCompletionThreadAffinity")]
    enum Awaitable_AwaiterCompletionThreadAffinity: i32 {
        BackgroundThread = 2i32,
        MainThread = 1i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Awaitable+DoubleBufferedAwaitableList")]
cordl_type! {
    #[il2cpp("UnityEngine", "Awaitable/DoubleBufferedAwaitableList", feature = "UnityEngine+Awaitable+DoubleBufferedAwaitableList")]
    class Awaitable_DoubleBufferedAwaitableList: __il::Il2CppObject {
        fields {
            pub _awaitables: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Awaitable_AwaitableAndFrameIndex>>,
            pub _scratch: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Awaitable_AwaitableAndFrameIndex>>,
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn SwapAndComplete();
            inst fn _ctor() = ".ctor";
        }
    }
}
