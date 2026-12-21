use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+AddressablesImpl")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AddressablesImpl", feature = "UnityEngine+AddressableAssets+AddressablesImpl")]
    class AddressablesImpl: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>,
        }
        fields {
            pub m_ResourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>,
            pub m_InstanceProvider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IInstanceProvider>,
            pub m_CatalogRequestsTimeout: i32,
            pub SceneProvider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider>,
            pub m_ResourceLocators: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocatorInfo>>>,
            pub m_InitializationOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>,
            pub m_ActiveCheckUpdateOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>,
            pub m_ActiveUpdateOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>>>,
            pub m_OnHandleCompleteAction: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
            pub m_OnSceneHandleCompleteAction: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
            pub m_OnHandleDestroyedAction: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
            pub m_resultToHandle: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
            pub m_SceneInstances: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
            pub m_ActiveCleanBundleCacheOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool>,
            pub hasStartedInitialization: bool,
        }
        consts {
            kCacheDataFolder: &'static str = "{UnityEngine.Application.persistentDataPath}/com.unity.addressables/";
        }
        types {
            #[cfg(feature = "UnityEngine+AddressableAssets+AddressablesImpl+LoadResourceLocationKeyOp")]
            pub LoadResourceLocationKeyOp = crate::UnityEngine::AddressableAssets::AddressablesImpl_LoadResourceLocationKeyOp;
            #[cfg(feature = "UnityEngine+AddressableAssets+AddressablesImpl+LoadResourceLocationKeysOp")]
            pub LoadResourceLocationKeysOp = crate::UnityEngine::AddressableAssets::AddressablesImpl_LoadResourceLocationKeysOp;
        }
        methods {
            inst fn AddResourceLocator(loc: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>, localCatalogHash: __il::Gc<__il::Il2CppString>, remoteCatalogLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            inst fn AutoReleaseHandleOnTypelessCompletion<TObject>(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>);
            inst fn CheckForCatalogUpdates(autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>;
            inst fn CheckForCatalogUpdatesWithChain(autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>;
            inst fn CleanBundleCacheWithChain_AsyncOperationHandle_1_0(depOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>, forceSingleThreading: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool> = "CleanBundleCacheWithChain";
            inst fn CleanBundleCacheWithChain_IEnumerable_1_1(catalogIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, forceSingleThreading: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool> = "CleanBundleCacheWithChain";
            inst fn CleanBundleCache_AsyncOperationHandle_1_1(depOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>, forceSingleThreading: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool> = "CleanBundleCache";
            inst fn CleanBundleCache_IEnumerable_1_0(catalogIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, forceSingleThreading: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool> = "CleanBundleCache";
            inst fn ClearDependencyCacheAsync_IEnumerable2(keys: __il::Gc<crate::System::Collections::IEnumerable>, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool> = "ClearDependencyCacheAsync";
            inst fn ClearDependencyCacheAsync_IList_1_1(locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool> = "ClearDependencyCacheAsync";
            inst fn ClearDependencyCacheAsync_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool> = "ClearDependencyCacheAsync";
            inst fn ClearDependencyCacheForKey(key: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn ClearResourceLocators();
            inst fn ClearTrackHandles();
            inst fn ComputeCatalogSizeWithChain(catalogLoc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<i64>;
            inst fn CreateCatalogLocationWithHashDependencies_IResourceLocation0<T>(catalogLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::ResourceLocationBase> = "CreateCatalogLocationWithHashDependencies";
            inst fn CreateCatalogLocationWithHashDependencies_Il2CppString1<T>(catalogLocation: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::ResourceLocationBase> = "CreateCatalogLocationWithHashDependencies";
            inst fn CreateCatalogLocationWithHashDependencies_Il2CppString_Il2CppString2<T>(catalogPath: __il::Gc<__il::Il2CppString>, hashFilePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::ResourceLocationBase> = "CreateCatalogLocationWithHashDependencies";
            inst fn CreateUnloadSceneWithChain_AsyncOperationHandle0(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, unloadOptions: crate::UnityEngine::SceneManagement::UnloadSceneOptions, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "CreateUnloadSceneWithChain";
            inst fn CreateUnloadSceneWithChain_AsyncOperationHandle_1_1(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>, unloadOptions: crate::UnityEngine::SceneManagement::UnloadSceneOptions, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "CreateUnloadSceneWithChain";
            inst fn DownloadDependenciesAsyncWithChain_IEnumerable_Addressables_MergeMode__cordl_bool2(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, keys: __il::Gc<crate::System::Collections::IEnumerable>, mode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle = "DownloadDependenciesAsyncWithChain";
            inst fn DownloadDependenciesAsyncWithChain_IList_1__cordl_bool1(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle = "DownloadDependenciesAsyncWithChain";
            inst fn DownloadDependenciesAsyncWithChain_Il2CppObject__cordl_bool0(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, key: __il::Gc<__il::Il2CppObject>, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle = "DownloadDependenciesAsyncWithChain";
            inst fn DownloadDependenciesAsync_IEnumerable_Addressables_MergeMode__cordl_bool2(keys: __il::Gc<crate::System::Collections::IEnumerable>, mode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle = "DownloadDependenciesAsync";
            inst fn DownloadDependenciesAsync_IList_1__cordl_bool1(locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle = "DownloadDependenciesAsync";
            inst fn DownloadDependenciesAsync_Il2CppObject__cordl_bool0(key: __il::Gc<__il::Il2CppObject>, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle = "DownloadDependenciesAsync";
            inst fn Equals(x: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, y: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> bool;
            inst fn EvaluateKey(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn GatherDependenciesFromLocations(locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>;
            inst fn GetDownloadSizeAsync_IEnumerable1(keys: __il::Gc<crate::System::Collections::IEnumerable>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<i64> = "GetDownloadSizeAsync";
            inst fn GetDownloadSizeAsync_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<i64> = "GetDownloadSizeAsync";
            inst fn GetDownloadSizeWithChain_IEnumerable1(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, keys: __il::Gc<crate::System::Collections::IEnumerable>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<i64> = "GetDownloadSizeWithChain";
            inst fn GetDownloadSizeWithChain_Il2CppObject0(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, key: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<i64> = "GetDownloadSizeWithChain";
            inst fn GetHashCode(loc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> i32;
            inst fn GetLocatorInfo(c: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocatorInfo>;
            inst fn GetRemoteCatalogHeaderSize(catalogLoc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<i64>;
            inst fn GetResourceLocations_IEnumerable_Addressables_MergeMode_ByRefMut1(keys: __il::Gc<crate::System::Collections::IEnumerable>, _cordl_type: __il::Gc<crate::System::Type>, merge: crate::UnityEngine::AddressableAssets::Addressables_MergeMode, locations: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>>) -> bool = "GetResourceLocations";
            inst fn GetResourceLocations_Il2CppObject_ByRefMut0(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, locations: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>>) -> bool = "GetResourceLocations";
            inst fn InitializeAsync_1() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>> = "InitializeAsync";
            inst fn InitializeAsync_Il2CppString_Il2CppString__cordl_bool0(runtimeDataPath: __il::Gc<__il::Il2CppString>, providerSuffix: __il::Gc<__il::Il2CppString>, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>> = "InitializeAsync";
            inst fn InitializeAsync__cordl_bool2(autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>> = "InitializeAsync";
            inst fn InstantiateAsync_IResourceLocation_InstantiationParameters__cordl_bool5(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, instantiateParameters: crate::UnityEngine::ResourceManagement::ResourceProviders::InstantiationParameters, trackHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>> = "InstantiateAsync";
            inst fn InstantiateAsync_IResourceLocation_Transform__cordl_bool__cordl_bool0(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, parent: __il::Gc<crate::UnityEngine::Transform>, instantiateInWorldSpace: bool, trackHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>> = "InstantiateAsync";
            inst fn InstantiateAsync_IResourceLocation_Vector3_Quaternion_Transform__cordl_bool1(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parent: __il::Gc<crate::UnityEngine::Transform>, trackHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>> = "InstantiateAsync";
            inst fn InstantiateAsync_Il2CppObject_InstantiationParameters__cordl_bool4(key: __il::Gc<__il::Il2CppObject>, instantiateParameters: crate::UnityEngine::ResourceManagement::ResourceProviders::InstantiationParameters, trackHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>> = "InstantiateAsync";
            inst fn InstantiateAsync_Il2CppObject_Transform__cordl_bool__cordl_bool2(key: __il::Gc<__il::Il2CppObject>, parent: __il::Gc<crate::UnityEngine::Transform>, instantiateInWorldSpace: bool, trackHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>> = "InstantiateAsync";
            inst fn InstantiateAsync_Il2CppObject_Vector3_Quaternion_Transform__cordl_bool3(key: __il::Gc<__il::Il2CppObject>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parent: __il::Gc<crate::UnityEngine::Transform>, trackHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>> = "InstantiateAsync";
            inst fn InstantiateWithChain_IResourceLocation1(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, instantiateParameters: crate::UnityEngine::ResourceManagement::ResourceProviders::InstantiationParameters, trackHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>> = "InstantiateWithChain";
            inst fn InstantiateWithChain_Il2CppObject0(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, key: __il::Gc<__il::Il2CppObject>, instantiateParameters: crate::UnityEngine::ResourceManagement::ResourceProviders::InstantiationParameters, trackHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>> = "InstantiateWithChain";
            inst fn InternalUnloadScene(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>, unloadOptions: crate::UnityEngine::SceneManagement::UnloadSceneOptions, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>;
            inst fn IsCatalogCached(catalogLoc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, remoteHash: crate::UnityEngine::Hash128) -> bool;
            inst fn LoadAssetAsync_IResourceLocation0<TObject>(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "LoadAssetAsync";
            inst fn LoadAssetAsync_Il2CppObject1<TObject>(key: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "LoadAssetAsync";
            inst fn LoadAssetWithChain_IResourceLocation0<TObject>(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, loc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "LoadAssetWithChain";
            inst fn LoadAssetWithChain_Il2CppObject1<TObject>(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, key: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "LoadAssetWithChain";
            inst fn LoadAssetsAsync_IEnumerable_Addressables_MergeMode__cordl_bool1<TObject>(keys: __il::Gc<crate::System::Collections::IEnumerable>, callback: __il::Gc<crate::System::Action_1<TObject>>, mode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<TObject>>> = "LoadAssetsAsync";
            inst fn LoadAssetsAsync_IList_1__cordl_bool0<TObject>(locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, callback: __il::Gc<crate::System::Action_1<TObject>>, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<TObject>>> = "LoadAssetsAsync";
            inst fn LoadAssetsAsync_Il2CppObject__cordl_bool2<TObject>(key: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action_1<TObject>>, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<TObject>>> = "LoadAssetsAsync";
            inst fn LoadAssetsWithChain_IEnumerable_Addressables_MergeMode__cordl_bool1<TObject>(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, keys: __il::Gc<crate::System::Collections::IEnumerable>, callback: __il::Gc<crate::System::Action_1<TObject>>, mode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<TObject>>> = "LoadAssetsWithChain";
            inst fn LoadAssetsWithChain_IList_1__cordl_bool0<TObject>(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, callback: __il::Gc<crate::System::Action_1<TObject>>, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<TObject>>> = "LoadAssetsWithChain";
            inst fn LoadAssetsWithChain_Il2CppObject__cordl_bool2<TObject>(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, key: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action_1<TObject>>, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<TObject>>> = "LoadAssetsWithChain";
            inst fn LoadContentCatalogAsync(catalogPath: __il::Gc<__il::Il2CppString>, autoReleaseHandle: bool, providerSuffix: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>;
            inst fn LoadResourceLocationsAsync_IEnumerable_Addressables_MergeMode_Type0(keys: __il::Gc<crate::System::Collections::IEnumerable>, mode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode, _cordl_type: __il::Gc<crate::System::Type>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>> = "LoadResourceLocationsAsync";
            inst fn LoadResourceLocationsAsync_Il2CppObject_Type1(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>> = "LoadResourceLocationsAsync";
            inst fn LoadResourceLocationsWithChain_IEnumerable_Addressables_MergeMode_Type0(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, keys: __il::Gc<crate::System::Collections::IEnumerable>, mode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode, _cordl_type: __il::Gc<crate::System::Type>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>> = "LoadResourceLocationsWithChain";
            inst fn LoadResourceLocationsWithChain_Il2CppObject_Type1(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>> = "LoadResourceLocationsWithChain";
            inst fn LoadSceneAsync_IResourceLocation1(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, releaseMode: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneReleaseMode, activateOnLoad: bool, priority: i32, trackHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "LoadSceneAsync";
            inst fn LoadSceneAsync_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, releaseMode: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneReleaseMode, activateOnLoad: bool, priority: i32, trackHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "LoadSceneAsync";
            inst fn LoadSceneWithChain_IResourceLocation1(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, key: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, releaseMode: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneReleaseMode, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "LoadSceneWithChain";
            inst fn LoadSceneWithChain_Il2CppObject0(dep: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, key: __il::Gc<__il::Il2CppObject>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, releaseMode: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneReleaseMode, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "LoadSceneWithChain";
            inst fn Log(msg: __il::Gc<__il::Il2CppString>);
            inst fn LogError(msg: __il::Gc<__il::Il2CppString>);
            inst fn LogErrorFormat(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn LogException_AsyncOperationHandle_Exception0(op: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, ex: __il::Gc<crate::System::Exception>) = "LogException";
            inst fn LogException_Exception1(ex: __il::Gc<crate::System::Exception>) = "LogException";
            inst fn LogFormat(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn LogWarning(msg: __il::Gc<__il::Il2CppString>);
            inst fn LogWarningFormat(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New(alloc: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IAllocationStrategy>);
            inst fn OnHandleCompleted(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle);
            inst fn OnHandleDestroyed(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle);
            inst fn OnSceneHandleCompleted(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle);
            inst fn OnSceneUnloaded(scene: crate::UnityEngine::SceneManagement::Scene);
            inst fn QueueEditorUpdateIfNeeded();
            inst fn ReleaseInstance(instance: __il::Gc<crate::UnityEngine::GameObject>) -> bool;
            inst fn ReleaseSceneManagerOperation();
            inst fn Release_AsyncOperationHandle2(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle) = "Release";
            inst fn Release_AsyncOperationHandle_1_1<TObject>(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>) = "Release";
            inst fn Release_TObject0<TObject>(obj: TObject) = "Release";
            inst fn RemoveResourceLocator(loc: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>);
            inst fn ResolveInternalId(id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn TrackHandle_AsyncOperationHandle2(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle = "TrackHandle";
            inst fn TrackHandle_AsyncOperationHandle_1_0(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "TrackHandle";
            inst fn TrackHandle_AsyncOperationHandle_1_1<TObject>(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "TrackHandle";
            inst fn UnloadSceneAsync_AsyncOperationHandle1(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, unloadOptions: crate::UnityEngine::SceneManagement::UnloadSceneOptions, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "UnloadSceneAsync";
            inst fn UnloadSceneAsync_AsyncOperationHandle_1_2(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>, unloadOptions: crate::UnityEngine::SceneManagement::UnloadSceneOptions, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "UnloadSceneAsync";
            inst fn UnloadSceneAsync_SceneInstance0(scene: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance, unloadOptions: crate::UnityEngine::SceneManagement::UnloadSceneOptions, autoReleaseHandle: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "UnloadSceneAsync";
            inst fn UpdateCatalogs(catalogIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, autoReleaseHandle: bool, autoCleanBundleCache: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>>>;
            static fn WrapAsDownloadLocations(locations: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>);
            inst fn _GetRemoteCatalogHeaderSize_b__102_0(getOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::Networking::UnityWebRequest>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<i64> = "<GetRemoteCatalogHeaderSize>b__102_0";
            inst fn _TrackHandle_b__73_0(sceneHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>) = "<TrackHandle>b__73_0";
            inst fn _ctor(alloc: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IAllocationStrategy>) = ".ctor";
            inst fn get_ActiveSceneInstances() -> i32;
            inst fn get_BuildPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CatalogRequestsTimeout() -> i32;
            inst fn get_CatalogsWithAvailableUpdates() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_ChainOperation() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle;
            inst fn get_InstanceProvider() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IInstanceProvider>;
            inst fn get_InternalIdTransformFunc() -> __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, __il::Gc<__il::Il2CppString>>>;
            inst fn get_PlayerBuildDataPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ResourceLocators() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>>>;
            inst fn get_ResourceManager() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>;
            inst fn get_RuntimePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ShouldChainRequest() -> bool;
            inst fn get_StreamingAssetsSubFolder() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TrackedHandleCount() -> i32;
            inst fn get_WebRequestOverride() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Networking::UnityWebRequest>>>;
            inst fn set_CatalogRequestsTimeout(value: i32);
            inst fn set_InstanceProvider(value: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IInstanceProvider>);
            inst fn set_InternalIdTransformFunc(value: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, __il::Gc<__il::Il2CppString>>>);
            inst fn set_WebRequestOverride(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Networking::UnityWebRequest>>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+AddressablesImpl+LoadResourceLocationKeyOp"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AddressablesImpl/LoadResourceLocationKeyOp", feature = "UnityEngine+AddressableAssets+AddressablesImpl+LoadResourceLocationKeyOp")]
    class AddressablesImpl_LoadResourceLocationKeyOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>> {
        fields {
            pub m_Keys: __il::Gc<__il::Il2CppObject>,
            pub m_locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>,
            pub m_Addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>,
            pub m_ResourceType: __il::Gc<crate::System::Type>,
        }
        methods {
            virtual(28) fn Execute();
            inst fn Init(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>, t: __il::Gc<crate::System::Type>, keys: __il::Gc<__il::Il2CppObject>);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+AddressablesImpl+LoadResourceLocationKeysOp"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AddressablesImpl/LoadResourceLocationKeysOp", feature = "UnityEngine+AddressableAssets+AddressablesImpl+LoadResourceLocationKeysOp")]
    class AddressablesImpl_LoadResourceLocationKeysOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>> {
        fields {
            pub m_Key: __il::Gc<crate::System::Collections::IEnumerable>,
            pub m_MergeMode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode,
            pub m_locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>,
            pub m_Addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>,
            pub m_ResourceType: __il::Gc<crate::System::Type>,
        }
        methods {
            virtual(28) fn Execute();
            inst fn Init(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>, t: __il::Gc<crate::System::Type>, key: __il::Gc<crate::System::Collections::IEnumerable>, mergeMode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
