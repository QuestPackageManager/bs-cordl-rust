use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ChainOperationTypelessDepedency_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement", "ChainOperationTypelessDepedency`1", feature = "UnityEngine+ResourceManagement+ChainOperationTypelessDepedency_1")]
    class ChainOperationTypelessDepedency_1<TObject>: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<TObject> {
        fields {
            pub m_DepOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle,
            pub m_WrappedOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>,
            pub m_depStatus: crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus,
            pub m_wrapStatus: crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus,
            pub m_Callback: __il::Gc<crate::System::Func_2<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>,
            pub m_CachedOnWrappedCompleted: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>,
            pub m_ReleaseDependenciesOnFailure: bool,
        }
        methods {
            virtual(29) fn Destroy();
            virtual(28) fn Execute();
            virtual(32) fn GetDependencies(deps: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(35) fn GetDownloadStatus(visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus;
            inst fn Init(dependentOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, callback: __il::Gc<crate::System::Func_2<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>, releaseDependenciesOnFailure: bool);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn OnWrappedCompleted(x: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>);
            inst fn RefreshDownloadStatus(visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>);
            virtual(34) fn ReleaseDependencies();
            inst fn _ctor() = ".ctor";
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
            virtual(30) fn get_Progress() -> f32;
            inst fn get_WrappedOp() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>;
        }
    }
}
