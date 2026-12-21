use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+Product")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "Product", feature = "OculusStudios+Platform+Core+Product")]
    class Product: __il::Il2CppObject {
        fields {
            pub _definition: __il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>,
            pub _children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::Platform::Core::Product>>>,
            pub idForVendor: __il::Gc<__il::Il2CppString>,
            pub dlcInstallStatus: crate::OculusStudios::Platform::Core::InstallStatus,
            pub _selfOwned: bool,
        }
        methods {
            ctor fn New(definition: __il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>, idForVendor: __il::Gc<__il::Il2CppString>, dlcInstallStatus: crate::OculusStudios::Platform::Core::InstallStatus, selfOwned: bool);
            inst fn SetChildren(children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::Platform::Core::Product>>>);
            inst fn _ctor(definition: __il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>, idForVendor: __il::Gc<__il::Il2CppString>, dlcInstallStatus: crate::OculusStudios::Platform::Core::InstallStatus, selfOwned: bool) = ".ctor";
            inst fn get_children() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::OculusStudios::Platform::Core::Product>>>;
            inst fn get_definition() -> __il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>;
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_owned() -> bool;
            inst fn get_ownershipRequirement() -> crate::OculusStudios::Platform::Core::OwnershipRequirement;
        }
    }
}
