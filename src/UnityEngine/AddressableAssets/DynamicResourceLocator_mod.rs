use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+DynamicResourceLocator")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "DynamicResourceLocator", feature = "UnityEngine+AddressableAssets+DynamicResourceLocator")]
    class DynamicResourceLocator: __il::Il2CppObject {
        implements {
            crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator,
        }
        fields {
            pub m_Addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>,
            pub m_AtlasSpriteProviderId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn CreateDynamicLocations(_cordl_type: __il::Gc<crate::System::Type>, locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, locName: __il::Gc<__il::Il2CppString>, subKey: __il::Gc<__il::Il2CppString>, mainLoc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            inst fn Locate(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, locations: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>>) -> bool;
            ctor fn New(addr: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>);
            inst fn _ctor(addr: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>) = ".ctor";
            inst fn get_AllLocations() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>;
            inst fn get_AtlasSpriteProviderId() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_LocatorId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
