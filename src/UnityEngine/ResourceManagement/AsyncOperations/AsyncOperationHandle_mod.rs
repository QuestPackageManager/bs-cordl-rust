use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+AsyncOperationHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "AsyncOperationHandle", feature = "UnityEngine+ResourceManagement+AsyncOperations+AsyncOperationHandle")]
    struct AsyncOperationHandle {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub m_InternalOp: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>,
            pub m_Version: i32,
            pub m_LocationName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Acquire() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle;
            inst fn Convert<T>() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<T>;
            inst fn Equals(other: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle) -> bool;
            inst fn GetDependencies(deps: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn GetDownloadStatus() -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus;
            virtual(2) fn GetHashCode() -> i32;
            inst fn InternalGetDownloadStatus(visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus;
            inst fn IsValid() -> bool;
            inst fn Release();
            inst fn ReleaseHandleOnCompletion();
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn WaitForCompletion() -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor_IAsyncOperation0(op: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>) = ".ctor";
            inst fn _ctor_Il2CppString2(op: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>, locationName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_1(op: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>, version: i32) = ".ctor";
            inst fn _ctor_i32_Il2CppString3(op: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>, version: i32, locationName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn add_Completed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn add_Destroyed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_InternalOp() -> __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>;
            inst fn get_IsDone() -> bool;
            inst fn get_LocationName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_OperationException() -> __il::Gc<crate::System::Exception>;
            inst fn get_PercentComplete() -> f32;
            inst fn get_ReferenceCount() -> i32;
            inst fn get_Result() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Status() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationStatus;
            inst fn get_Task() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_Version() -> i32;
            inst fn remove_Completed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn remove_Destroyed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn set_LocationName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
