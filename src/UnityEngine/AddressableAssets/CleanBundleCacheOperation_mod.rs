use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+CleanBundleCacheOperation")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "CleanBundleCacheOperation", feature = "UnityEngine+AddressableAssets+CleanBundleCacheOperation")]
    class CleanBundleCacheOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<bool> {
        implements {
            crate::UnityEngine::ResourceManagement::IUpdateReceiver,
        }
        fields {
            pub m_Addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>,
            pub m_DepOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>,
            pub m_CacheDirsForRemoval: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_EnumerationThread: __il::Gc<crate::System::Threading::Thread>,
            pub m_BaseCachePath: __il::Gc<__il::Il2CppString>,
            pub m_UseMultiThreading: bool,
        }
        methods {
            inst fn CompleteInternal(result: bool, success: bool, errorMsg: __il::Gc<__il::Il2CppString>);
            virtual(29) fn Destroy();
            inst fn DetermineCacheDirsNotInUse_HashSet_1_1(cacheDirsInUse: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>) = "DetermineCacheDirsNotInUse";
            inst fn DetermineCacheDirsNotInUse_Il2CppObject0(data: __il::Gc<__il::Il2CppObject>) = "DetermineCacheDirsNotInUse";
            virtual(28) fn Execute();
            inst fn GetCacheDirsInUse(catalogOps: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>;
            virtual(32) fn GetDependencies(dependencies: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>, forceSingleThreading: bool);
            inst fn RemoveCacheEntries();
            inst fn Start(depOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool>;
            inst fn UnityEngine_ResourceManagement_IUpdateReceiver_Update(unscaledDeltaTime: f32) = "UnityEngine.ResourceManagement.IUpdateReceiver.Update";
            inst fn _ctor(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>, forceSingleThreading: bool) = ".ctor";
        }
    }
}
