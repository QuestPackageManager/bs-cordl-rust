use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AddressablesInternalBridge+Runtime+CatalogLocationData")]
cordl_type! {
    #[il2cpp("AddressablesInternalBridge.Runtime", "CatalogLocationData", feature = "AddressablesInternalBridge+Runtime+CatalogLocationData")]
    class CatalogLocationData: __il::Il2CppObject {
        fields {
            pub _LocatorId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _LocalHash_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _CatalogLocation_k__BackingField: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>,
        }
        methods {
            ctor fn New(locatorId: __il::Gc<__il::Il2CppString>, localHash: __il::Gc<__il::Il2CppString>, resourceLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            inst fn _ctor(locatorId: __il::Gc<__il::Il2CppString>, localHash: __il::Gc<__il::Il2CppString>, resourceLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) = ".ctor";
            inst fn get_CatalogLocation() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>;
            inst fn get_LocalHash() -> __il::Gc<__il::Il2CppString>;
            inst fn get_LocatorId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
