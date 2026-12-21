use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+ResourceLocatorInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "ResourceLocatorInfo", feature = "UnityEngine+AddressableAssets+ResourceLocatorInfo")]
    class ResourceLocatorInfo: __il::Il2CppObject {
        fields {
            pub _Locator_k__BackingField: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>,
            pub _LocalHash_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _CatalogLocation_k__BackingField: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>,
            pub _ContentUpdateAvailable_k__BackingField: bool,
        }
        methods {
            ctor fn New(loc: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>, localHash: __il::Gc<__il::Il2CppString>, remoteCatalogLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            inst fn UpdateContent(locator: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>, hash: __il::Gc<__il::Il2CppString>, loc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            inst fn _ctor(loc: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>, localHash: __il::Gc<__il::Il2CppString>, remoteCatalogLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) = ".ctor";
            inst fn get_CanUpdateContent() -> bool;
            inst fn get_CatalogLocation() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>;
            inst fn get_ContentUpdateAvailable() -> bool;
            inst fn get_HashLocation() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>;
            inst fn get_LocalHash() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Locator() -> __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>;
            inst fn set_CatalogLocation(value: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            inst fn set_ContentUpdateAvailable(value: bool);
            inst fn set_LocalHash(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Locator(value: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator>);
        }
    }
}
