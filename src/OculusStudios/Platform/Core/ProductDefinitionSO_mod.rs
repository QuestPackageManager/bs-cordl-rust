use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+ProductDefinitionSO")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "ProductDefinitionSO", feature = "OculusStudios+Platform+Core+ProductDefinitionSO")]
    class ProductDefinitionSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::OculusStudios::Platform::Core::IProductDefinition,
        }
        fields {
            pub _id: __il::Gc<__il::Il2CppString>,
            pub _idForVendor: __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<crate::OculusStudios::Platform::Core::Vendor, __il::Gc<__il::Il2CppString>>>,
            pub _children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::Platform::Core::ProductDefinitionSO>>>,
            pub _ownershipRequirement: crate::OculusStudios::Platform::Core::OwnershipRequirement,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_children() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>>>;
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_idForVendor() -> __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<crate::OculusStudios::Platform::Core::Vendor, __il::Gc<__il::Il2CppString>>>;
            inst fn get_ownershipRequirement() -> crate::OculusStudios::Platform::Core::OwnershipRequirement;
        }
    }
}
