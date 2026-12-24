use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+IAsyncOperation")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "IAsyncOperation", feature = "UnityEngine+ResourceManagement+AsyncOperations+IAsyncOperation")]
    interface IAsyncOperation, contract = IAsyncOperation_Methods {
        methods {
            virtual(4) fn DecrementReferenceCount();
            virtual(13) fn GetDependencies(deps: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(8) fn GetDownloadStatus(visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus;
            virtual(0) fn GetResultAsObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn IncrementReferenceCount();
            virtual(19) fn InvokeCompletionEvent();
            virtual(21) fn Start(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, dependency: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, updateCallbacks: __il::Gc<crate::GlobalNamespace::DelegateList_1<f32>>);
            virtual(23) fn WaitForCompletion();
            virtual(15) fn add_CompletedTypeless(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(17) fn add_Destroyed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(3) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
            virtual(22) fn get_Handle() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle;
            virtual(11) fn get_IsDone() -> bool;
            virtual(14) fn get_IsRunning() -> bool;
            virtual(10) fn get_OperationException() -> __il::Gc<crate::System::Exception>;
            virtual(7) fn get_PercentComplete() -> f32;
            virtual(6) fn get_ReferenceCount() -> i32;
            virtual(1) fn get_ResultType() -> __il::Gc<crate::System::Type>;
            virtual(9) fn get_Status() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationStatus;
            virtual(20) fn get_Task() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppObject>>>;
            virtual(2) fn get_Version() -> i32;
            virtual(16) fn remove_CompletedTypeless(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(18) fn remove_Destroyed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(12) fn set_OnDestroy(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>);
        }
    }
}
