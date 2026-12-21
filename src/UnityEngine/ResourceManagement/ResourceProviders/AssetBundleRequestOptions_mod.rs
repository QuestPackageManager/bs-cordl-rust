use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+AssetBundleRequestOptions"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "AssetBundleRequestOptions", feature = "UnityEngine+ResourceManagement+ResourceProviders+AssetBundleRequestOptions")]
    class AssetBundleRequestOptions: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::ResourceLocations::ILocationSizeData,
        }
        fields {
            pub m_Hash: __il::Gc<__il::Il2CppString>,
            pub m_Crc: u32,
            pub m_Timeout: i32,
            pub m_ChunkedTransfer: bool,
            pub m_RedirectLimit: i32,
            pub m_RetryCount: i32,
            pub m_BundleName: __il::Gc<__il::Il2CppString>,
            pub m_AssetLoadMode: crate::UnityEngine::ResourceManagement::ResourceProviders::AssetLoadMode,
            pub m_BundleSize: i64,
            pub m_UseCrcForCachedBundles: bool,
            pub m_UseUWRForLocalBundles: bool,
            pub m_ClearOtherCachedVersionsWhenLoaded: bool,
        }
        methods {
            virtual(5) fn ComputeSize(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>) -> i64;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AssetLoadMode() -> crate::UnityEngine::ResourceManagement::ResourceProviders::AssetLoadMode;
            inst fn get_BundleName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_BundleSize() -> i64;
            inst fn get_ChunkedTransfer() -> bool;
            inst fn get_ClearOtherCachedVersionsWhenLoaded() -> bool;
            inst fn get_Crc() -> u32;
            inst fn get_Hash() -> __il::Gc<__il::Il2CppString>;
            inst fn get_RedirectLimit() -> i32;
            inst fn get_RetryCount() -> i32;
            inst fn get_Timeout() -> i32;
            inst fn get_UseCrcForCachedBundle() -> bool;
            inst fn get_UseUnityWebRequestForLocalBundles() -> bool;
            inst fn set_AssetLoadMode(value: crate::UnityEngine::ResourceManagement::ResourceProviders::AssetLoadMode);
            inst fn set_BundleName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_BundleSize(value: i64);
            inst fn set_ChunkedTransfer(value: bool);
            inst fn set_ClearOtherCachedVersionsWhenLoaded(value: bool);
            inst fn set_Crc(value: u32);
            inst fn set_Hash(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RedirectLimit(value: i32);
            inst fn set_RetryCount(value: i32);
            inst fn set_Timeout(value: i32);
            inst fn set_UseCrcForCachedBundle(value: bool);
            inst fn set_UseUnityWebRequestForLocalBundles(value: bool);
        }
    }
}
