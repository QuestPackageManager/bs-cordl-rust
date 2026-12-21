use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+GroupOperation")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "GroupOperation", feature = "UnityEngine+ResourceManagement+AsyncOperations+GroupOperation")]
    class GroupOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>> {
        implements {
            crate::UnityEngine::ResourceManagement::AsyncOperations::ICachable,
        }
        fields {
            pub m_InternalOnComplete: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
            pub m_LoadedCount: i32,
            pub m_Settings: crate::UnityEngine::ResourceManagement::AsyncOperations::GroupOperation_GroupOperationSettings,
            pub debugName: __il::Gc<__il::Il2CppString>,
            pub _UnityEngine_ResourceManagement_AsyncOperations_ICachable_Key_k__BackingField: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>,
            pub m_CachedDependencyLocations: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            k_MaxDebugNameLength: i32 = 2000i32;
            k_MaxDisplayedLocationLength: i32 = 45i32;
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+AsyncOperations+GroupOperation+GroupOperationSettings")]
            pub GroupOperationSettings = crate::UnityEngine::ResourceManagement::AsyncOperations::GroupOperation_GroupOperationSettings;
        }
        methods {
            inst fn CompleteIfDependenciesComplete();
            inst fn DependenciesAreUnchanged(deps: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>) -> bool;
            virtual(29) fn Destroy();
            virtual(28) fn Execute();
            virtual(32) fn GetDependencies(deps: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn GetDependentOps() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>;
            virtual(35) fn GetDownloadStatus(visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus;
            inst fn Init_GroupOperation_GroupOperationSettings1(operations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>, settings: crate::UnityEngine::ResourceManagement::AsyncOperations::GroupOperation_GroupOperationSettings) = "Init";
            inst fn Init__cordl_bool__cordl_bool0(operations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>, releaseDependenciesOnFailure: bool, allowFailedDependencies: bool) = "Init";
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn OnOperationCompleted(op: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle);
            virtual(34) fn ReleaseDependencies();
            inst fn UnityEngine_ResourceManagement_AsyncOperations_ICachable_get_Key() -> __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey> = "UnityEngine.ResourceManagement.AsyncOperations.ICachable.get_Key";
            inst fn UnityEngine_ResourceManagement_AsyncOperations_ICachable_set_Key(value: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>) = "UnityEngine.ResourceManagement.AsyncOperations.ICachable.set_Key";
            inst fn _ctor() = ".ctor";
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
            virtual(30) fn get_Progress() -> f32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+GroupOperation+GroupOperationSettings"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "GroupOperation/GroupOperationSettings")]
    enum GroupOperation_GroupOperationSettings: i32 {
        AllowFailedDependencies = 2i32,
        None = 0i32,
        ReleaseDependenciesOnFailure = 1i32,
    }
}
