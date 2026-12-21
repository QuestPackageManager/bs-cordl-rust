use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+ProviderOperation_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "ProviderOperation`1", feature = "UnityEngine+ResourceManagement+AsyncOperations+ProviderOperation_1")]
    class ProviderOperation_1<TObject>: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<TObject> {
        implements {
            crate::UnityEngine::ResourceManagement::AsyncOperations::ICachable,
            crate::UnityEngine::ResourceManagement::AsyncOperations::IGenericProviderOperation,
        }
        fields {
            pub m_ReleaseDependenciesOnFailure: bool,
            pub m_GetProgressCallback: __il::Gc<crate::System::Func_1<f32>>,
            pub m_GetDownloadProgressCallback: __il::Gc<crate::System::Func_1<crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus>>,
            pub m_WaitForCompletionCallback: __il::Gc<crate::System::Func_1<bool>>,
            pub m_ProviderCompletedCalled: bool,
            pub m_DownloadStatus: crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus,
            pub m_Provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider>,
            pub m_DepOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>,
            pub m_Location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>,
            pub m_ProvideHandleVersion: i32,
            pub m_NeedsRelease: bool,
            pub _UnityEngine_ResourceManagement_AsyncOperations_ICachable_Key_k__BackingField: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>,
            pub m_ResourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>,
        }
        consts {
            kInvalidHandleMsg: &'static str = "The ProvideHandle is invalid. After the handle has been completed, it can no longer be used";
            k_OperationWaitingToCompletePercentComplete: f32 = 0.99f32;
        }
        methods {
            virtual(29) fn Destroy();
            virtual(28) fn Execute();
            inst fn GetDependencies_IList_1_1(dstList: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppObject>>>) = "GetDependencies";
            virtual(32) fn GetDependencies_List_1_0(deps: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>) = "GetDependencies";
            inst fn GetDependency<TDepObject>(index: i32) -> TDepObject;
            virtual(35) fn GetDownloadStatus(visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus;
            inst fn Init_ResourceManager_IResourceProvider_IResourceLocation_AsyncOperationHandle_1_0(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, depOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>) = "Init";
            inst fn Init__cordl_bool1(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, depOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>, releaseDependenciesOnFailure: bool) = "Init";
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn ProviderCompleted<T>(result: T, status: bool, e: __il::Gc<crate::System::Exception>);
            virtual(34) fn ReleaseDependencies();
            inst fn SetDownloadProgressCallback(callback: __il::Gc<crate::System::Func_1<crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus>>);
            inst fn SetProgressCallback(callback: __il::Gc<crate::System::Func_1<f32>>);
            inst fn SetWaitForCompletionCallback(callback: __il::Gc<crate::System::Func_1<bool>>);
            inst fn UnityEngine_ResourceManagement_AsyncOperations_ICachable_get_Key() -> __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey> = "UnityEngine.ResourceManagement.AsyncOperations.ICachable.get_Key";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_ICachable_set_Key(value: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>) = "UnityEngine.ResourceManagement.AsyncOperations.ICachable.set_Key";
            inst fn WaitForCompletionHandler() -> bool;
            inst fn _ctor() = ".ctor";
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DependencyCount() -> i32;
            inst fn get_Location() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>;
            virtual(30) fn get_Progress() -> f32;
            inst fn get_ProvideHandleVersion() -> i32;
            inst fn get_RequestedType() -> __il::Gc<crate::System::Type>;
        }
    }
}
