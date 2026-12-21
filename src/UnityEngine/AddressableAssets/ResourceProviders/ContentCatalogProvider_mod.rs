use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+ResourceProviders+ContentCatalogProvider"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceProviders", "ContentCatalogProvider", feature = "UnityEngine+AddressableAssets+ResourceProviders+ContentCatalogProvider")]
    class ContentCatalogProvider: crate::UnityEngine::ResourceManagement::ResourceProviders::ResourceProviderBase, fields_at = 0x1c {
        fields {
            pub DisableCatalogUpdateOnStart: bool,
            pub IsLocalCatalogInBundle: bool,
            pub m_LocationToCatalogLoadOpMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, __il::Gc<crate::UnityEngine::AddressableAssets::ResourceProviders::ContentCatalogProvider_InternalOp>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+AddressableAssets+ResourceProviders+ContentCatalogProvider+DependencyHashIndex")]
            pub DependencyHashIndex = crate::UnityEngine::AddressableAssets::ResourceProviders::ContentCatalogProvider_DependencyHashIndex;
            #[cfg(feature = "UnityEngine+AddressableAssets+ResourceProviders+ContentCatalogProvider+InternalOp")]
            pub InternalOp = crate::UnityEngine::AddressableAssets::ResourceProviders::ContentCatalogProvider_InternalOp;
        }
        methods {
            ctor fn New(resourceManagerInstance: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>);
            virtual(17) fn Provide(providerInterface: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle);
            virtual(15) fn Release(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, obj: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(resourceManagerInstance: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+ResourceProviders+ContentCatalogProvider+DependencyHashIndex"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceProviders", "ContentCatalogProvider/DependencyHashIndex")]
    enum ContentCatalogProvider_DependencyHashIndex: i32 {
        Cache = 1i32,
        Count = 3i32,
        Local = 2i32,
        Remote = 0i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+ResourceProviders+ContentCatalogProvider+InternalOp"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceProviders", "ContentCatalogProvider/InternalOp", feature = "UnityEngine+AddressableAssets+ResourceProviders+ContentCatalogProvider+InternalOp")]
    class ContentCatalogProvider_InternalOp: __il::Il2CppObject {
        fields {
            pub m_LocalDataPath: __il::Gc<__il::Il2CppString>,
            pub m_RemoteHashValue: __il::Gc<__il::Il2CppString>,
            pub m_LocalHashValue: __il::Gc<__il::Il2CppString>,
            pub m_ProviderInterface: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle,
            pub m_ContentCatalogData: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>,
            pub m_ContentCatalogDataLoadOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>>,
            pub m_BundledCatalog: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceProviders::ContentCatalogProvider_InternalOp_BundledCatalog>,
            pub m_Retried: bool,
            pub m_DisableCatalogUpdateOnStart: bool,
            pub m_IsLocalCatalogInBundle: bool,
        }
        consts {
            kCatalogExt: &'static str = ".json";
        }
        types {
            #[cfg(feature = "UnityEngine+AddressableAssets+ResourceProviders+ContentCatalogProvider+InternalOp+BundledCatalog")]
            pub BundledCatalog = crate::UnityEngine::AddressableAssets::ResourceProviders::ContentCatalogProvider_InternalOp_BundledCatalog;
        }
        methods {
            inst fn CanLoadCatalogFromBundle(idToLoad: __il::Gc<__il::Il2CppString>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> bool;
            inst fn CatalogLoadOpCompleteCallback(op: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>>);
            inst fn DetermineIdToLoad(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, dependencyObjects: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppObject>>>, disableCatalogUpdateOnStart: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn GetTransformedInternalId(loc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<__il::Il2CppString>;
            inst fn LoadCatalog(idToLoad: __il::Gc<__il::Il2CppString>, loadCatalogFromLocalBundle: bool);
            ctor fn New();
            inst fn OnCatalogLoaded(ccd: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>);
            inst fn Release();
            inst fn Start(providerInterface: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle, disableCatalogUpdateOnStart: bool, isLocalCatalogInBundle: bool);
            inst fn WaitForCompletionCallback() -> bool;
            inst fn _LoadCatalog_b__14_0(ccd: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>) = "<LoadCatalog>b__14_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+ResourceProviders+ContentCatalogProvider+InternalOp+BundledCatalog"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceProviders", "ContentCatalogProvider/InternalOp/BundledCatalog", feature = "UnityEngine+AddressableAssets+ResourceProviders+ContentCatalogProvider+InternalOp+BundledCatalog")]
    class ContentCatalogProvider_InternalOp_BundledCatalog: __il::Il2CppObject {
        fields {
            pub m_BundlePath: __il::Gc<__il::Il2CppString>,
            pub m_OpInProgress: bool,
            pub m_LoadBundleRequest: __il::Gc<crate::UnityEngine::AssetBundleCreateRequest>,
            pub m_CatalogAssetBundle: __il::Gc<crate::UnityEngine::AssetBundle>,
            pub m_LoadTextAssetRequest: __il::Gc<crate::UnityEngine::AssetBundleRequest>,
            pub m_CatalogData: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>,
            pub m_WebRequestQueueOperation: __il::Gc<crate::UnityEngine::ResourceManagement::WebRequestQueueOperation>,
            pub m_RequestOperation: __il::Gc<crate::UnityEngine::AsyncOperation>,
            pub m_WebRequestTimeout: i32,
            pub OnLoaded: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>>>,
        }
        methods {
            virtual(1) fn Finalize();
            inst fn LoadCatalogFromBundleAsync();
            inst fn LoadTextAssetRequestComplete(op: __il::Gc<crate::UnityEngine::AsyncOperation>);
            ctor fn New(bundlePath: __il::Gc<__il::Il2CppString>, webRequestTimeout: i32);
            inst fn Unload();
            inst fn WaitForCompletion() -> bool;
            inst fn WebRequestOperationCompleted(op: __il::Gc<crate::UnityEngine::AsyncOperation>);
            inst fn _LoadCatalogFromBundleAsync_b__19_0(loadOp: __il::Gc<crate::UnityEngine::AsyncOperation>) = "<LoadCatalogFromBundleAsync>b__19_0";
            inst fn _LoadCatalogFromBundleAsync_b__19_1(asyncOp: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>) = "<LoadCatalogFromBundleAsync>b__19_1";
            inst fn _ctor(bundlePath: __il::Gc<__il::Il2CppString>, webRequestTimeout: i32) = ".ctor";
            inst fn add_OnLoaded(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>>>);
            inst fn get_OpInProgress() -> bool;
            inst fn get_OpIsSuccess() -> bool;
            inst fn remove_OnLoaded(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>>>);
        }
    }
}
