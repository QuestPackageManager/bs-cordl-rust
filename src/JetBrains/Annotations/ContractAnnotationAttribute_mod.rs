use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+ContractAnnotationAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "ContractAnnotationAttribute", feature = "JetBrains+Annotations+ContractAnnotationAttribute")]
    class ContractAnnotationAttribute: crate::System::Attribute {
        fields {
            pub _Contract_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ForceFullStates_k__BackingField: bool,
        }
        methods {
            ctor fn New_Il2CppString0(contract: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool1(contract: __il::Gc<__il::Il2CppString>, forceFullStates: bool);
            inst fn _ctor_Il2CppString0(contract: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool1(contract: __il::Gc<__il::Il2CppString>, forceFullStates: bool) = ".ctor";
            inst fn get_Contract() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ForceFullStates() -> bool;
            inst fn set_Contract(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ForceFullStates(value: bool);
        }
    }
}
