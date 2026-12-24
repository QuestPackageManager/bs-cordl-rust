use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+IResourceProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "IResourceProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+IResourceProvider")]
    interface IResourceProvider, contract = IResourceProvider_Methods {
        methods {
            virtual(2) fn CanProvide(_cordl_type: __il::Gc<crate::System::Type>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> bool;
            virtual(1) fn GetDefaultType(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<crate::System::Type>;
            virtual(3) fn Provide(provideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle);
            virtual(4) fn Release(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, asset: __il::Gc<__il::Il2CppObject>);
            virtual(5) fn get_BehaviourFlags() -> crate::UnityEngine::ResourceManagement::ResourceProviders::ProviderBehaviourFlags;
            virtual(0) fn get_ProviderId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
