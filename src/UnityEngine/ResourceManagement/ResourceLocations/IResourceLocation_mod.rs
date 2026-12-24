use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceLocations+IResourceLocation")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceLocations", "IResourceLocation", feature = "UnityEngine+ResourceManagement+ResourceLocations+IResourceLocation")]
    interface IResourceLocation, contract = IResourceLocation_Methods {
        methods {
            virtual(3) fn Hash(resultType: __il::Gc<crate::System::Type>) -> i32;
            virtual(6) fn get_Data() -> __il::Gc<__il::Il2CppObject>;
            virtual(2) fn get_Dependencies() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>;
            virtual(4) fn get_DependencyHashCode() -> i32;
            virtual(5) fn get_HasDependencies() -> bool;
            virtual(0) fn get_InternalId() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_PrimaryKey() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_ProviderId() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_ResourceType() -> __il::Gc<crate::System::Type>;
        }
    }
}
