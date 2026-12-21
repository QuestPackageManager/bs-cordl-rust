use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+ProductDefinition")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "ProductDefinition", feature = "OculusStudios+Platform+Core+ProductDefinition")]
    class ProductDefinition: __il::Il2CppObject {
        implements {
            crate::OculusStudios::Platform::Core::IProductDefinition,
        }
        fields {
            pub _id: __il::Gc<__il::Il2CppString>,
            pub _idForVendor: __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<crate::OculusStudios::Platform::Core::Vendor, __il::Gc<__il::Il2CppString>>>,
            pub _children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::Platform::Core::ProductDefinition>>>,
            pub _ownershipRequirement: crate::OculusStudios::Platform::Core::OwnershipRequirement,
        }
        methods {
            ctor fn New(id: __il::Gc<__il::Il2CppString>, idForVendor: __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<crate::OculusStudios::Platform::Core::Vendor, __il::Gc<__il::Il2CppString>>>, children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::Platform::Core::ProductDefinition>>>, ownershipRequirement: crate::OculusStudios::Platform::Core::OwnershipRequirement);
            inst fn _ctor(id: __il::Gc<__il::Il2CppString>, idForVendor: __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<crate::OculusStudios::Platform::Core::Vendor, __il::Gc<__il::Il2CppString>>>, children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::Platform::Core::ProductDefinition>>>, ownershipRequirement: crate::OculusStudios::Platform::Core::OwnershipRequirement) = ".ctor";
            inst fn get_children() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>>>;
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_idForVendor() -> __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<crate::OculusStudios::Platform::Core::Vendor, __il::Gc<__il::Il2CppString>>>;
            inst fn get_ownershipRequirement() -> crate::OculusStudios::Platform::Core::OwnershipRequirement;
        }
    }
}
