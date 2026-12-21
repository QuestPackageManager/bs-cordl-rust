use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+ResourceLocators+ResourceLocationMap")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceLocators", "ResourceLocationMap", feature = "UnityEngine+AddressableAssets+ResourceLocators+ResourceLocationMap")]
    class ResourceLocationMap: __il::Il2CppObject {
        implements {
            crate::UnityEngine::AddressableAssets::ResourceLocators::IResourceLocator,
        }
        fields {
            pub _LocatorId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub locations: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>>>,
        }
        methods {
            inst fn Add_IList_1_1(key: __il::Gc<__il::Il2CppObject>, locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>) = "Add";
            inst fn Add_IResourceLocation0(key: __il::Gc<__il::Il2CppObject>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) = "Add";
            inst fn Locate(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, locations: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>>) -> bool;
            ctor fn New_IList_1_1(id: __il::Gc<__il::Il2CppString>, locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationData>>>);
            ctor fn New_i32_0(id: __il::Gc<__il::Il2CppString>, capacity: i32);
            inst fn _ctor_IList_1_1(id: __il::Gc<__il::Il2CppString>, locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationData>>>) = ".ctor";
            inst fn _ctor_i32_0(id: __il::Gc<__il::Il2CppString>, capacity: i32) = ".ctor";
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_Locations() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>>>;
            inst fn get_LocatorId() -> __il::Gc<__il::Il2CppString>;
            inst fn set_LocatorId(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
