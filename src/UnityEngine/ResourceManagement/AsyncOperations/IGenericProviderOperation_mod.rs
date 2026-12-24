use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+IGenericProviderOperation"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "IGenericProviderOperation", feature = "UnityEngine+ResourceManagement+AsyncOperations+IGenericProviderOperation")]
    interface IGenericProviderOperation, contract = IGenericProviderOperation_Methods {
        methods {
            virtual(5) fn GetDependencies(dstList: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppObject>>>);
            virtual(6) fn GetDependency<TDepObject>(index: i32) -> TDepObject;
            virtual(0) fn Init_ResourceManager_IResourceProvider_IResourceLocation_AsyncOperationHandle_1_0(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, depOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>) = "Init";
            virtual(1) fn Init__cordl_bool1(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, depOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>, releaseDependenciesOnFailure: bool) = "Init";
            virtual(8) fn ProviderCompleted<T>(result: T, status: bool, e: __il::Gc<crate::System::Exception>);
            virtual(10) fn SetDownloadProgressCallback(callback: __il::Gc<crate::System::Func_1<crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus>>);
            virtual(7) fn SetProgressCallback(callback: __il::Gc<crate::System::Func_1<f32>>);
            virtual(11) fn SetWaitForCompletionCallback(callback: __il::Gc<crate::System::Func_1<bool>>);
            virtual(4) fn get_DependencyCount() -> i32;
            virtual(3) fn get_Location() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>;
            virtual(2) fn get_ProvideHandleVersion() -> i32;
            virtual(9) fn get_RequestedType() -> __il::Gc<crate::System::Type>;
        }
    }
}
