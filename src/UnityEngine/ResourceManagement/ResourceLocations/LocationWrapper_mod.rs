use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceLocations+LocationWrapper")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceLocations", "LocationWrapper", feature = "UnityEngine+ResourceManagement+ResourceLocations+LocationWrapper")]
    class LocationWrapper: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation,
        }
        fields {
            pub m_InternalLocation: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>,
        }
        methods {
            inst fn Hash(resultType: __il::Gc<crate::System::Type>) -> i32;
            ctor fn New(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            inst fn _ctor(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) = ".ctor";
            inst fn get_Data() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Dependencies() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>;
            inst fn get_DependencyHashCode() -> i32;
            inst fn get_HasDependencies() -> bool;
            inst fn get_InternalId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PrimaryKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ProviderId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ResourceType() -> __il::Gc<crate::System::Type>;
        }
    }
}
