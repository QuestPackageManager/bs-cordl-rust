use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+InstallationRoutineCheckpoint")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "InstallationRoutineCheckpoint", feature = "Meta+XR+BuildingBlocks+InstallationRoutineCheckpoint")]
    class InstallationRoutineCheckpoint: __il::Il2CppObject {
        fields {
            pub _installationRoutineId: __il::Gc<__il::Il2CppString>,
            pub _installationVariants: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::BuildingBlocks::VariantCheckpoint>>>,
        }
        methods {
            ctor fn New(installationRoutineId: __il::Gc<__il::Il2CppString>, installationVariants: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::BuildingBlocks::VariantCheckpoint>>>);
            inst fn _ctor(installationRoutineId: __il::Gc<__il::Il2CppString>, installationVariants: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::BuildingBlocks::VariantCheckpoint>>>) = ".ctor";
            inst fn get_InstallationRoutineId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_InstallationVariants() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::BuildingBlocks::VariantCheckpoint>>>;
        }
    }
}
