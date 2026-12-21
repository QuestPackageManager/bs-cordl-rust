use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorBindInfo")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorBindInfo", feature = "Zenject+SubContainerCreatorBindInfo")]
    class SubContainerCreatorBindInfo: __il::Il2CppObject {
        fields {
            pub _DefaultParentName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _CreateKernel_k__BackingField: bool,
            pub _KernelType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_CreateKernel() -> bool;
            inst fn get_DefaultParentName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_KernelType() -> __il::Gc<crate::System::Type>;
            inst fn set_CreateKernel(value: bool);
            inst fn set_DefaultParentName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_KernelType(value: __il::Gc<crate::System::Type>);
        }
    }
}
