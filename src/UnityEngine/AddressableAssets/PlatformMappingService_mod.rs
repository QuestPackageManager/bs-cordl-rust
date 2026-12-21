use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+PlatformMappingService")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "PlatformMappingService", feature = "UnityEngine+AddressableAssets+PlatformMappingService")]
    class PlatformMappingService: __il::Il2CppObject {
        methods {
            static fn GetAddressablesPlatformInternal(platform: crate::UnityEngine::RuntimePlatform) -> crate::UnityEngine::AddressableAssets::AddressablesPlatform;
            static fn GetAddressablesPlatformPathInternal(platform: crate::UnityEngine::RuntimePlatform) -> __il::Gc<__il::Il2CppString>;
            static fn GetPlatformPathSubFolder() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
