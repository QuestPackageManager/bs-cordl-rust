use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+UpdateCatalogsOperation")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "UpdateCatalogsOperation", feature = "UnityEngine+AddressableAssets+UpdateCatalogsOperation")]
    class UpdateCatalogsOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>>> {
        fields {
            pub m_Addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>,
            pub m_LocatorInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocatorInfo>>>,
            pub m_DepOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>,
            pub m_CleanCacheOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool>,
            pub m_AutoCleanBundleCache: bool,
        }
        methods {
            virtual(29) fn Destroy();
            virtual(28) fn Execute();
            virtual(32) fn GetDependencies(dependencies: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>);
            inst fn OnCleanCacheCompleted(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool>, catalogs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>>);
            inst fn Start(catalogIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, autoCleanBundleCache: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>>>;
            inst fn _ctor(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>) = ".ctor";
        }
    }
}
