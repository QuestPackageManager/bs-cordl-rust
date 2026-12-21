use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+MetaRemoteAssets+MetaRemoteAssetsManager")]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets", "MetaRemoteAssetsManager", feature = "BGLib+MetaRemoteAssets+MetaRemoteAssetsManager")]
    class MetaRemoteAssetsManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _platformStr: __il::Gc<__il::Il2CppString>,
            pub _initializationCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _initializationTask: __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>,
            pub _updateCatalogTask: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub _graphAccessToken: __il::Gc<__il::Il2CppString>,
            pub _appAccessToken: __il::Gc<__il::Il2CppString>,
            pub _graphAppId: __il::Gc<__il::Il2CppString>,
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _remoteCatalogLoader: __il::Gc<crate::BGLib::MetaRemoteAssets::IRemoteCatalogLoader>,
            pub _inBuildGameVersion: __il::Gc<__il::Il2CppString>,
            pub _metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>,
            pub didCatalogLoadOrUpdateEvent: __il::Gc<crate::System::Action>,
        }
        consts {
            kCatalogRequestsTimeoutInSeconds: i32 = 10i32;
            kMetaServerCatalogPath: &'static str = "beat-saber/remote-assets/download/catalog.json";
            kPlatformInjectId: &'static str = "MetaRemoteAssetsManager_platform_injectId";
            kProductionServerHost: &'static str = "https://www.oculus.com";
        }
        types {
            #[cfg(feature = "BGLib+MetaRemoteAssets+MetaRemoteAssetsManager+AddResourceLocatorInput")]
            pub AddResourceLocatorInput = crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager_AddResourceLocatorInput;
        }
        methods {
            static fn CreateAddResourceLocatorInput(resourceLocator: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>, isRemote: bool) -> __il::Gc<crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager_AddResourceLocatorInput>;
            inst fn Dispose();
            static fn DownloadRemoteCatalogAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            static fn GetSecondLevelDomain(url: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn Initialize();
            inst fn InitializeInternalAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            static fn InternalIdTransformFunc(resourceLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<__il::Il2CppString>;
            static fn IsMetaAddressableRequest(request: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>) -> bool;
            static fn IsMetaAddressableUrl(url: __il::Gc<__il::Il2CppString>) -> bool;
            static fn MakeRemoteCatalogTopPriority();
            ctor fn New(networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>, platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>, remoteCatalogLoader: __il::Gc<crate::BGLib::MetaRemoteAssets::IRemoteCatalogLoader>, metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>, platformStr: __il::Gc<__il::Il2CppString>, inBuildGameVersion: __il::Gc<__il::Il2CppString>);
            static fn ResetServerHostForNoDomainReload();
            static fn SetCatalogRequestsTimeout();
            static fn SetServerHost(remoteAssetsBaseUrl: __il::Gc<__il::Il2CppString>);
            static fn TryLoadCachedRemoteCatalogAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn UpdateCatalogsAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn UpdateCatalogsInternalAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WaitInitAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn WebRequestOverride(request: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>);
            inst fn _ctor(networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>, platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>, remoteCatalogLoader: __il::Gc<crate::BGLib::MetaRemoteAssets::IRemoteCatalogLoader>, metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>, platformStr: __il::Gc<__il::Il2CppString>, inBuildGameVersion: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn add_didCatalogLoadOrUpdateEvent(value: __il::Gc<crate::System::Action>);
            static fn get_RemoteCatalogPath() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_didCatalogLoadOrUpdateEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(
    feature = "cordl_class_BGLib+MetaRemoteAssets+MetaRemoteAssetsManager+AddResourceLocatorInput"
)]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets", "MetaRemoteAssetsManager/AddResourceLocatorInput", feature = "BGLib+MetaRemoteAssets+MetaRemoteAssetsManager+AddResourceLocatorInput")]
    class MetaRemoteAssetsManager_AddResourceLocatorInput: __il::Il2CppObject {
        fields {
            pub ResourceLocator: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>,
            pub LocalHash: __il::Gc<__il::Il2CppString>,
            pub CatalogLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>,
        }
        methods {
            ctor fn New(resourceLocator: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>, localHash: __il::Gc<__il::Il2CppString>, catalogLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            inst fn _ctor(resourceLocator: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>, localHash: __il::Gc<__il::Il2CppString>, catalogLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) = ".ctor";
        }
    }
}
