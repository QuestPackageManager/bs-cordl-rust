use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyDescriptionAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyDescriptionAttribute", feature = "System+Reflection+AssemblyDescriptionAttribute")]
    class AssemblyDescriptionAttribute: crate::System::Attribute {
        fields {
            pub _Description_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(description: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(description: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
