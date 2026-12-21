use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+Initialization+InitializationOperation")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.Initialization", "InitializationOperation", feature = "UnityEngine+AddressableAssets+Initialization+InitializationOperation")]
    class InitializationOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>> {
        fields {
            pub m_rtdOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::Initialization::ResourceManagerRuntimeData>>,
            pub m_loadCatalogOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>,
            pub m_ProviderSuffix: __il::Gc<__il::Il2CppString>,
            pub m_Addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>,
            pub m_InitGroupOps: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::InitalizationObjectsOperation>,
        }
        methods {
            static fn CreateInitializationOperation(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>, playerSettingsLocation: __il::Gc<__il::Il2CppString>, providerSuffix: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>;
            virtual(28) fn Execute();
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            inst fn LoadContentCatalogInternal(catalogs: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, index: i32, locMap: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationMap>, remoteHashLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>;
            static fn LoadContentCatalog_AddressablesImpl_IResourceLocation_Il2CppString_IResourceLocation0(addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>, loc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, providerSuffix: __il::Gc<__il::Il2CppString>, remoteHashLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>> = "LoadContentCatalog";
            inst fn LoadContentCatalog_IResourceLocation_Il2CppString_IResourceLocation1(loc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, providerSuffix: __il::Gc<__il::Il2CppString>, remoteHashLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>> = "LoadContentCatalog";
            inst fn LoadOpComplete(op: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>, catalogs: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, locMap: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationMap>, index: i32, remoteHashLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            static fn LoadProvider(addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>, providerData: crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData, providerSuffix: __il::Gc<__il::Il2CppString>);
            ctor fn New(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>);
            static fn OnCatalogDataLoaded(addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>, op: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>>, providerSuffix: __il::Gc<__il::Il2CppString>, remoteHashLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>;
            inst fn _ctor(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>) = ".ctor";
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
            virtual(30) fn get_Progress() -> f32;
        }
    }
}
