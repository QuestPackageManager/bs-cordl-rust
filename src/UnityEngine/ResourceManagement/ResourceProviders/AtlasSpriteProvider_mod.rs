use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+AtlasSpriteProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "AtlasSpriteProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+AtlasSpriteProvider")]
    class AtlasSpriteProvider: crate::UnityEngine::ResourceManagement::ResourceProviders::ResourceProviderBase {
        methods {
            ctor fn New();
            virtual(17) fn Provide(providerInterface: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle);
            virtual(15) fn Release(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, obj: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
