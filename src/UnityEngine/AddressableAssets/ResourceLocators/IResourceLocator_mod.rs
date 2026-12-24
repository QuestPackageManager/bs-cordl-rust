use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+ResourceLocators+IResourceLocator")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceLocators", "IResourceLocator", feature = "UnityEngine+AddressableAssets+ResourceLocators+IResourceLocator")]
    interface IResourceLocator, contract = IResourceLocator_Methods {
        methods {
            virtual(2) fn Locate(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, locations: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>>) -> bool;
            virtual(1) fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>;
            virtual(0) fn get_LocatorId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
