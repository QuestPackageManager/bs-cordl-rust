use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+AssetBundleProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "AssetBundleProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+AssetBundleProvider")]
    class AssetBundleProvider: crate::UnityEngine::ResourceManagement::ResourceProviders::ResourceProviderBase {
        methods {
            virtual(20) fn CreateCacheKeyForLocation(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, desiredType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>;
            virtual(16) fn GetDefaultType(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<crate::System::Type>;
            static fn Init();
            ctor fn New();
            virtual(17) fn Provide(providerInterface: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle);
            virtual(15) fn Release(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, asset: __il::Gc<__il::Il2CppObject>);
            virtual(19) fn ShouldRetryDownloadError(uwrResult: __il::Gc<crate::UnityEngine::ResourceManagement::Util::UnityWebRequestResult>) -> bool;
            static fn WaitForAllUnloadingBundlesToComplete();
            inst fn _ctor() = ".ctor";
            static fn get_AssetBundleCount() -> i32;
            static fn get_UnloadingAssetBundleCount() -> i32;
            static fn get_UnloadingBundles() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::AssetBundleUnloadOperation>>>;
            static fn set_UnloadingBundles(value: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::AssetBundleUnloadOperation>>>);
        }
    }
}
