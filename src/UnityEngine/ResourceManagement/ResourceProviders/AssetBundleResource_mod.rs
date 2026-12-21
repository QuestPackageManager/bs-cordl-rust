use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+AssetBundleResource")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "AssetBundleResource", feature = "UnityEngine+ResourceManagement+ResourceProviders+AssetBundleResource")]
    class AssetBundleResource: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::IUpdateReceiver,
            crate::UnityEngine::ResourceManagement::ResourceProviders::IAssetBundleResource,
        }
        fields {
            pub m_AssetBundle: __il::Gc<crate::UnityEngine::AssetBundle>,
            pub m_RequestOperation: __il::Gc<crate::UnityEngine::AsyncOperation>,
            pub m_WebRequestQueueOperation: __il::Gc<crate::UnityEngine::ResourceManagement::WebRequestQueueOperation>,
            pub m_ProvideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle,
            pub m_Options: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::AssetBundleRequestOptions>,
            pub cacheStatus: crate::UnityEngine::ResourceManagement::ResourceProviders::AssetBundleResource_CacheStatus,
            pub m_RequestCompletedCallbackCalled: bool,
            pub m_Retries: i32,
            pub m_Source: crate::UnityEngine::ResourceManagement::Util::BundleSource,
            pub m_BytesToDownload: i64,
            pub m_DownloadedBytes: i64,
            pub m_Completed: bool,
            pub m_UnloadOperation: __il::Gc<crate::UnityEngine::AssetBundleUnloadOperation>,
            pub m_TransformedInternalId: __il::Gc<__il::Il2CppString>,
            pub m_PreloadRequest: __il::Gc<crate::UnityEngine::AssetBundleRequest>,
            pub m_PreloadCompleted: bool,
            pub m_LastDownloadedByteCount: u64,
            pub m_TimeoutTimer: f32,
            pub m_TimeoutOverFrames: i32,
            pub m_DownloadOnly: bool,
            pub m_LastFrameCount: i32,
            pub m_TimeSecSinceLastUpdate: f32,
            pub m_RequestRetryCallback: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::ResourceManagement::Util::UnityWebRequestResult>, bool>>,
        }
        consts {
            k_WaitForWebRequestMainThreadSleep: i32 = 1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceProviders+AssetBundleResource+CacheStatus")]
            pub CacheStatus = crate::UnityEngine::ResourceManagement::ResourceProviders::AssetBundleResource_CacheStatus;
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceProviders+AssetBundleResource+LoadType")]
            pub LoadType = crate::UnityEngine::ResourceManagement::ResourceProviders::AssetBundleResource_LoadType;
        }
        methods {
            inst fn AddBeginWebRequestHandler(webRequestQueueOperation: __il::Gc<crate::UnityEngine::ResourceManagement::WebRequestQueueOperation>);
            inst fn AddCallbackInvokeIfDone(operation: __il::Gc<crate::UnityEngine::AsyncOperation>, callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::AsyncOperation>>>);
            inst fn BeginOperation();
            inst fn BeginWebRequestOperation(asyncOp: __il::Gc<crate::UnityEngine::AsyncOperation>);
            inst fn CompleteBundleLoad(bundle: __il::Gc<crate::UnityEngine::AssetBundle>);
            inst fn CreateWebRequest_IResourceLocation0(loc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest> = "CreateWebRequest";
            inst fn CreateWebRequest_Il2CppString1(url: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest> = "CreateWebRequest";
            inst fn EnqueueWebRequest(internalId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::ResourceManagement::WebRequestQueueOperation>;
            inst fn GetAssetBundle() -> __il::Gc<crate::UnityEngine::AssetBundle>;
            inst fn GetAssetPreloadRequest() -> __il::Gc<crate::UnityEngine::AssetBundleRequest>;
            inst fn GetDownloadStatus() -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus;
            static fn GetLoadInfo_IResourceLocation_ResourceManager_ByRefMut1(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, loadType: __il::ByRefMut<crate::UnityEngine::ResourceManagement::ResourceProviders::AssetBundleResource_LoadType>, path: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) = "GetLoadInfo";
            static fn GetLoadInfo_ProvideHandle_ByRefMut0(handle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle, loadType: __il::ByRefMut<crate::UnityEngine::ResourceManagement::ResourceProviders::AssetBundleResource_LoadType>, path: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) = "GetLoadInfo";
            inst fn IsCached() -> bool;
            inst fn LoadLocalBundle();
            inst fn LocalRequestOperationCompleted(op: __il::Gc<crate::UnityEngine::AsyncOperation>);
            ctor fn New();
            inst fn OnUnloadOperationComplete(op: __il::Gc<crate::UnityEngine::AsyncOperation>);
            inst fn PercentComplete() -> f32;
            inst fn Start(provideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle, unloadOp: __il::Gc<crate::UnityEngine::AssetBundleUnloadOperation>, requestRetryCallback: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::ResourceManagement::Util::UnityWebRequestResult>, bool>>);
            inst fn Unload(unloadOp: __il::ByRefMut<__il::Gc<crate::UnityEngine::AssetBundleUnloadOperation>>) -> bool;
            inst fn Update(unscaledDeltaTime: f32);
            inst fn WaitForCompletionHandler() -> bool;
            inst fn WebRequestOperationCompleted(op: __il::Gc<crate::UnityEngine::AsyncOperation>);
            inst fn _AddBeginWebRequestHandler_b__46_0(asyncOp: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>) = "<AddBeginWebRequestHandler>b__46_0";
            inst fn _GetAssetPreloadRequest_b__33_0(operation: __il::Gc<crate::UnityEngine::AsyncOperation>) = "<GetAssetPreloadRequest>b__33_0";
            inst fn _ctor() = ".ctor";
            inst fn get_BytesToDownload() -> i64;
            inst fn get_HasTimedOut() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+AssetBundleResource+CacheStatus"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "AssetBundleResource/CacheStatus")]
    enum AssetBundleResource_CacheStatus: i32 {
        Cached = 1i32,
        NotCached = 2i32,
        Unknown = 0i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+AssetBundleResource+LoadType"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "AssetBundleResource/LoadType")]
    enum AssetBundleResource_LoadType: i32 {
        Local = 1i32,
        None = 0i32,
        Web = 2i32,
    }
}
