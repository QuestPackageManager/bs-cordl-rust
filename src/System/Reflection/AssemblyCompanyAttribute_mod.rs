use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyCompanyAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyCompanyAttribute", feature = "System+Reflection+AssemblyCompanyAttribute")]
    class AssemblyCompanyAttribute: crate::System::Attribute {
        fields {
            pub _Company_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(company: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(company: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
