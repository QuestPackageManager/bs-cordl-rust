use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+AsyncOperationBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "AsyncOperationBase`1", feature = "UnityEngine+ResourceManagement+AsyncOperations+AsyncOperationBase_1")]
    class AsyncOperationBase_1<TObject>: __il::Il2CppObject, contract = AsyncOperationBase_1_Methods {
        implements {
            crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation,
        }
        fields {
            pub _Result_k__BackingField: TObject,
            pub m_referenceCount: i32,
            pub m_Status: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationStatus,
            pub m_Error: __il::Gc<crate::System::Exception>,
            pub m_RM: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>,
            pub m_Version: i32,
            pub m_DestroyedAction: __il::Gc<crate::GlobalNamespace::DelegateList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
            pub m_CompletedActionT: __il::Gc<crate::GlobalNamespace::DelegateList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>,
            pub m_OnDestroyAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>,
            pub m_dependencyCompleteAction: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
            pub HasExecuted: bool,
            pub Executed: __il::Gc<crate::System::Action>,
            pub _IsRunning_k__BackingField: bool,
            pub m_taskCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<TObject>>,
            pub m_taskCompletionSourceTypeless: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<__il::Gc<__il::Il2CppObject>>>,
            pub m_InDeferredCallbackQueue: bool,
            pub m_UpdateCallbacks: __il::Gc<crate::GlobalNamespace::DelegateList_1<f32>>,
            pub m_UpdateCallback: __il::Gc<crate::System::Action_1<f32>>,
        }
        methods {
            inst fn Complete_Exception__cordl_bool2(result: TObject, success: bool, exception: __il::Gc<crate::System::Exception>, releaseDependenciesOnFailure: bool) = "Complete";
            inst fn Complete_Il2CppString0(result: TObject, success: bool, errorMsg: __il::Gc<__il::Il2CppString>) = "Complete";
            inst fn Complete_Il2CppString__cordl_bool1(result: TObject, success: bool, errorMsg: __il::Gc<__il::Il2CppString>, releaseDependenciesOnFailure: bool) = "Complete";
            inst fn DecrementReferenceCount();
            virtual(29) fn Destroy();
            abstract(28) fn Execute();
            virtual(32) fn GetDependencies(dependencies: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(35) fn GetDownloadStatus(visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus;
            inst fn IncrementReferenceCount();
            inst fn InvokeCompletionEvent();
            inst fn InvokeExecute();
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            inst fn MoveNext() -> bool;
            ctor fn New();
            inst fn RegisterForDeferredCallbackEvent(incrementReferenceCount: bool);
            virtual(34) fn ReleaseDependencies();
            inst fn Reset();
            static fn ShortenPath(p: __il::Gc<__il::Il2CppString>, keepExtension: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn Start(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, dependency: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, updateCallbacks: __il::Gc<crate::GlobalNamespace::DelegateList_1<f32>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_DecrementReferenceCount() = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.DecrementReferenceCount";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_GetDependencies(deps: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>) = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.GetDependencies";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_GetDownloadStatus(visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.GetDownloadStatus";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_GetResultAsObject() -> __il::Gc<__il::Il2CppObject> = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.GetResultAsObject";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_IncrementReferenceCount() = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.IncrementReferenceCount";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_InvokeCompletionEvent() = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.InvokeCompletionEvent";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_Start(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, dependency: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, updateCallbacks: __il::Gc<crate::GlobalNamespace::DelegateList_1<f32>>) = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.Start";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_add_CompletedTypeless(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>) = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.add_CompletedTypeless";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_add_Destroyed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>) = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.add_Destroyed";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_get_DebugName() -> __il::Gc<__il::Il2CppString> = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.get_DebugName";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_get_Handle() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.get_Handle";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_get_IsDone() -> bool = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.get_IsDone";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_get_OperationException() -> __il::Gc<crate::System::Exception> = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.get_OperationException";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_get_PercentComplete() -> f32 = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.get_PercentComplete";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_get_ReferenceCount() -> i32 = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.get_ReferenceCount";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_get_ResultType() -> __il::Gc<crate::System::Type> = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.get_ResultType";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_get_Status() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationStatus = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.get_Status";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_get_Task() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppObject>>> = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.get_Task";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_get_Version() -> i32 = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.get_Version";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_remove_CompletedTypeless(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>) = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.remove_CompletedTypeless";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_remove_Destroyed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>) = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.remove_Destroyed";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_IAsyncOperation_set_OnDestroy(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>) = "UnityEngine.ResourceManagement.AsyncOperations.IAsyncOperation.set_OnDestroy";
            inst fn UpdateCallback(unscaledDeltaTime: f32);
            inst fn WaitForCompletion();
            inst fn __ctor_b__38_0(o: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle) = "<.ctor>b__38_0";
            inst fn _ctor() = ".ctor";
            inst fn add_Completed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>);
            inst fn add_CompletedTypeless(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn add_Destroyed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn add_Executed(value: __il::Gc<crate::System::Action>);
            inst fn get_CompletedEventHasListeners() -> bool;
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DestroyedEventHasListeners() -> bool;
            inst fn get_Handle() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>;
            inst fn get_IsDone() -> bool;
            inst fn get_IsRunning() -> bool;
            inst fn get_OperationException() -> __il::Gc<crate::System::Exception>;
            inst fn get_PercentComplete() -> f32;
            virtual(30) fn get_Progress() -> f32;
            inst fn get_ReferenceCount() -> i32;
            inst fn get_Result() -> TObject;
            inst fn get_Status() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationStatus;
            inst fn get_Task() -> __il::Gc<crate::System::Threading::Tasks::Task_1<TObject>>;
            inst fn get_Version() -> i32;
            inst fn remove_Completed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>);
            inst fn remove_CompletedTypeless(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn remove_Destroyed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn remove_Executed(value: __il::Gc<crate::System::Action>);
            inst fn set_IsRunning(value: bool);
            inst fn set_OnDestroy(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>);
            inst fn set_OperationException(value: __il::Gc<crate::System::Exception>);
            inst fn set_Result(value: TObject);
        }
    }
}
