use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTask_1")]
cordl_type! {
    #[il2cpp("", "OVRTask`1", feature = "OVRTask_1")]
    struct OVRTask_1<TResult> {
        implements {
            crate::System::IDisposable,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRTask_1<TResult>>,
        }
        fields {
            pub _id: crate::System::Guid,
        }
        types {
            #[cfg(feature = "OVRTask_1+AwaitableSource")]
            pub AwaitableSource = crate::GlobalNamespace::OVRTask_1_AwaitableSource<TResult>;
            #[cfg(feature = "OVRTask_1+Awaiter")]
            pub Awaiter = crate::GlobalNamespace::OVRTask_1_Awaiter<TResult>;
            #[cfg(feature = "OVRTask_1+Callback")]
            pub Callback = crate::GlobalNamespace::OVRTask_1_Callback<TResult>;
            #[cfg(feature = "OVRTask_1+CallbackWithState_1")]
            pub CallbackWithState_1<T> = crate::GlobalNamespace::OVRTask_1_CallbackWithState_1<TResult, T>;
            #[cfg(feature = "OVRTask_1+CombinedTaskData")]
            pub CombinedTaskData = crate::GlobalNamespace::OVRTask_1_CombinedTaskData<TResult>;
            #[cfg(feature = "OVRTask_1+CombinedTaskDataWithCompletedTaskId")]
            pub CombinedTaskDataWithCompletedTaskId = crate::GlobalNamespace::OVRTask_1_CombinedTaskDataWithCompletedTaskId<TResult>;
            #[cfg(feature = "OVRTask_1+ContinueWithInvoker")]
            pub ContinueWithInvoker = crate::GlobalNamespace::OVRTask_1_ContinueWithInvoker<TResult>;
            #[cfg(feature = "OVRTask_1+ContinueWithRemover")]
            pub ContinueWithRemover = crate::GlobalNamespace::OVRTask_1_ContinueWithRemover<TResult>;
            #[cfg(feature = "OVRTask_1+IncrementalResultSubscriber_1")]
            pub IncrementalResultSubscriber_1<T> = crate::GlobalNamespace::OVRTask_1_IncrementalResultSubscriber_1<TResult, T>;
            #[cfg(feature = "OVRTask_1+InternalDataRemover")]
            pub InternalDataRemover = crate::GlobalNamespace::OVRTask_1_InternalDataRemover<TResult>;
            #[cfg(feature = "OVRTask_1+InternalData_1")]
            pub InternalData_1<T> = crate::GlobalNamespace::OVRTask_1_InternalData_1<TResult, T>;
            #[cfg(feature = "OVRTask_1+TaskSource")]
            pub TaskSource = crate::GlobalNamespace::OVRTask_1_TaskSource<TResult>;
        }
        methods {
            inst fn AddToPending() -> bool;
            inst fn ContinueWith_Action_1_0(onCompleted: __il::Gc<crate::System::Action_1<TResult>>) = "ContinueWith";
            inst fn ContinueWith_Action_2_T1<T>(onCompleted: __il::Gc<crate::System::Action_2<TResult, T>>, state: T) = "ContinueWith";
            inst fn Dispose();
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRTask_1_0(other: crate::GlobalNamespace::OVRTask_1<TResult>) -> bool = "Equals";
            inst fn GetAwaiter() -> crate::GlobalNamespace::OVRTask_1_Awaiter<TResult>;
            inst fn GetException() -> __il::Gc<crate::System::Exception>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetResult() -> TResult;
            inst fn NotifyIncrementalResult<TIncrementalResult>(incrementalResult: TIncrementalResult);
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetIncrementalResultCallback<TIncrementalResult>(onIncrementalResultAvailable: __il::Gc<crate::System::Action_1<TIncrementalResult>>);
            inst fn SetInternalData<T>(data: T);
            inst fn SetResult(result: TResult);
            inst fn ToAwaitable() -> __il::Gc<crate::UnityEngine::Awaitable_1<TResult>>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn ToValueTask() -> crate::System::Threading::Tasks::ValueTask_1<TResult>;
            inst fn TryGetInternalData<T>(data: __il::ByRefMut<T>) -> bool;
            inst fn TryGetResult(result: __il::ByRefMut<TResult>) -> bool;
            inst fn TryInvokeContinuation() -> bool;
            inst fn TryRemoveInternalData() -> bool;
            inst fn ValidateDelegateAndThrow(delegate: __il::Gc<__il::Il2CppObject>, paramName: __il::Gc<__il::Il2CppString>);
            static fn WhenAll_IEnumerable_1_1(tasks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRTask_1<TResult>>>) -> crate::GlobalNamespace::OVRTask_1<__il::Gc<__il::Il2CppArray<TResult>>> = "WhenAll";
            static fn WhenAll_List_1_0(tasks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRTask_1<TResult>>>, results: __il::Gc<crate::System::Collections::Generic::List_1<TResult>>) -> crate::GlobalNamespace::OVRTask_1<__il::Gc<crate::System::Collections::Generic::List_1<TResult>>> = "WhenAll";
            inst fn WithContinuation(continuation: __il::Gc<crate::System::Action>);
            inst fn WithInternalData<T>(data: T) -> crate::GlobalNamespace::OVRTask_1<TResult>;
            inst fn _ctor(id: crate::System::Guid) = ".ctor";
            inst fn get_HasResult() -> bool;
            inst fn get_IsCompleted() -> bool;
            inst fn get_IsFaulted() -> bool;
            inst fn get_IsPending() -> bool;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRTask_1<TResult>, rhs: crate::GlobalNamespace::OVRTask_1<TResult>) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRTask_1<TResult>, rhs: crate::GlobalNamespace::OVRTask_1<TResult>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+AwaitableSource")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/AwaitableSource", feature = "OVRTask_1+AwaitableSource")]
    class OVRTask_1_AwaitableSource<TResult>: crate::UnityEngine::AwaitableCompletionSource_1<TResult> {
        implements {
            crate::GlobalNamespace::OVRObjectPool_IPoolObject,
        }
        methods {
            ctor fn New();
            inst fn OnGet();
            inst fn OnReturn();
            inst fn SetResultAndReturnToPool(result: __il::ByRef<TResult>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+Awaiter")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/Awaiter", feature = "OVRTask_1+Awaiter")]
    struct OVRTask_1_Awaiter<TResult> {
        implements {
            crate::System::Runtime::CompilerServices::INotifyCompletion,
        }
        fields {
            pub _task: crate::GlobalNamespace::OVRTask_1<TResult>,
        }
        methods {
            inst fn GetResult() -> TResult;
            inst fn System_Runtime_CompilerServices_INotifyCompletion_OnCompleted(continuation: __il::Gc<crate::System::Action>) = "System.Runtime.CompilerServices.INotifyCompletion.OnCompleted";
            inst fn _ctor(task: crate::GlobalNamespace::OVRTask_1<TResult>) = ".ctor";
            inst fn get_IsCompleted() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+Callback")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/Callback", feature = "OVRTask_1+Callback")]
    struct OVRTask_1_Callback<TResult> {
        fields {
            pub _delegate: __il::Gc<crate::System::Action_1<TResult>>,
        }
        methods {
            static fn Add(taskId: crate::System::Guid, delegate: __il::Gc<crate::System::Action_1<TResult>>);
            static fn Clear();
            static fn Invoke_Guid_TResult0(taskId: crate::System::Guid, result: TResult) = "Invoke";
            inst fn Invoke_TResult1(result: TResult) = "Invoke";
            static fn Remove(taskId: crate::System::Guid) -> bool;
            inst fn _ctor(delegate: __il::Gc<crate::System::Action_1<TResult>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+CallbackWithState_1")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/CallbackWithState`1", feature = "OVRTask_1+CallbackWithState_1")]
    struct OVRTask_1_CallbackWithState_1<TResult, T> {
        fields {
            pub _data: T,
            pub _delegate: __il::Gc<crate::System::Action_2<TResult, T>>,
        }
        methods {
            static fn Add(taskId: crate::System::Guid, data: T, callback: __il::Gc<crate::System::Action_2<TResult, T>>);
            static fn Clear();
            static fn Invoke_Guid_TResult0(taskId: crate::System::Guid, result: TResult) = "Invoke";
            inst fn Invoke_TResult1(result: TResult) = "Invoke";
            static fn Remove(taskId: crate::System::Guid) -> bool;
            inst fn _ctor(data: T, delegate: __il::Gc<crate::System::Action_2<TResult, T>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+CombinedTaskData")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/CombinedTaskData", feature = "OVRTask_1+CombinedTaskData")]
    struct OVRTask_1_CombinedTaskData<TResult> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub Task: crate::GlobalNamespace::OVRTask_1<__il::Gc<crate::System::Collections::Generic::List_1<TResult>>>,
            pub _remainingTaskIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::System::Guid>>,
            pub _originalTaskOrder: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Guid>>,
            pub _completedTasks: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::Guid, TResult>>,
            pub _userOwnedResultList: __il::Gc<crate::System::Collections::Generic::List_1<TResult>>,
        }
        methods {
            inst fn Dispose();
            inst fn OnSingleTaskCompleted(taskId: crate::System::Guid, result: TResult);
            inst fn _ctor(tasks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRTask_1<TResult>>>, userOwnedResultList: __il::Gc<crate::System::Collections::Generic::List_1<TResult>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+CombinedTaskDataWithCompletedTaskId")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/CombinedTaskDataWithCompletedTaskId", feature = "OVRTask_1+CombinedTaskDataWithCompletedTaskId")]
    struct OVRTask_1_CombinedTaskDataWithCompletedTaskId<TResult> {
        fields {
            pub CompletedTaskId: crate::System::Guid,
            pub CombinedData: crate::GlobalNamespace::OVRTask_1_CombinedTaskData<TResult>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+ContinueWithInvoker")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/ContinueWithInvoker", feature = "OVRTask_1+ContinueWithInvoker")]
    class OVRTask_1_ContinueWithInvoker<TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(guid: crate::System::Guid, result: TResult, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(guid: crate::System::Guid, result: TResult);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+ContinueWithRemover")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/ContinueWithRemover", feature = "OVRTask_1+ContinueWithRemover")]
    class OVRTask_1_ContinueWithRemover<TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(guid: crate::System::Guid, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(guid: crate::System::Guid) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+IncrementalResultSubscriber_1")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/IncrementalResultSubscriber`1", feature = "OVRTask_1+IncrementalResultSubscriber_1")]
    class OVRTask_1_IncrementalResultSubscriber_1<TResult, T>: __il::Il2CppObject {
        methods {
            static fn Clear();
            static fn Notify(taskId: crate::System::Guid, result: T);
            static fn Remove(id: crate::System::Guid);
            static fn Set(taskId: crate::System::Guid, subscriber: __il::Gc<crate::System::Action_1<T>>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+InternalDataRemover")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/InternalDataRemover", feature = "OVRTask_1+InternalDataRemover")]
    class OVRTask_1_InternalDataRemover<TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(guid: crate::System::Guid, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(guid: crate::System::Guid) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+InternalData_1")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/InternalData`1", feature = "OVRTask_1+InternalData_1")]
    class OVRTask_1_InternalData_1<TResult, T>: __il::Il2CppObject {
        methods {
            static fn Clear();
            static fn Remove(taskId: crate::System::Guid) -> bool;
            static fn Set(taskId: crate::System::Guid, data: T);
            static fn TryGet(taskId: crate::System::Guid, data: __il::ByRefMut<T>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask_1+TaskSource")]
cordl_type! {
    #[il2cpp("", "OVRTask`1/TaskSource", feature = "OVRTask_1+TaskSource")]
    class OVRTask_1_TaskSource<TResult>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::OVRObjectPool_IPoolObject,
            crate::System::Threading::Tasks::Sources::IValueTaskSource_1<TResult>,
        }
        fields {
            pub _manualSource: crate::System::Threading::Tasks::Sources::ManualResetValueTaskSourceCore_1<TResult>,
            pub _Task_k__BackingField: crate::System::Threading::Tasks::ValueTask_1<TResult>,
        }
        methods {
            inst fn GetResult(token: i16) -> TResult;
            inst fn GetStatus(token: i16) -> crate::System::Threading::Tasks::Sources::ValueTaskSourceStatus;
            ctor fn New();
            inst fn OVRObjectPool_IPoolObject_OnGet() = "OVRObjectPool.IPoolObject.OnGet";
            inst fn OVRObjectPool_IPoolObject_OnReturn() = "OVRObjectPool.IPoolObject.OnReturn";
            inst fn OnCompleted(continuation: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>, token: i16, flags: crate::System::Threading::Tasks::Sources::ValueTaskSourceOnCompletedFlags);
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetResult(result: TResult);
            inst fn _ctor() = ".ctor";
            inst fn get_Task() -> crate::System::Threading::Tasks::ValueTask_1<TResult>;
            inst fn set_Task(value: crate::System::Threading::Tasks::ValueTask_1<TResult>);
        }
    }
}
