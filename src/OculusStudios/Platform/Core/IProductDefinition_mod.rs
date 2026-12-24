use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+IProductDefinition")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "IProductDefinition", feature = "OculusStudios+Platform+Core+IProductDefinition")]
    interface IProductDefinition, contract = IProductDefinition_Methods {
        methods {
            virtual(2) fn get_children() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>>>;
            virtual(0) fn get_id() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_idForVendor() -> __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<crate::OculusStudios::Platform::Core::Vendor, __il::Gc<__il::Il2CppString>>>;
            virtual(3) fn get_ownershipRequirement() -> crate::OculusStudios::Platform::Core::OwnershipRequirement;
        }
    }
}
