use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyDefaultAliasAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyDefaultAliasAttribute", feature = "System+Reflection+AssemblyDefaultAliasAttribute")]
    class AssemblyDefaultAliasAttribute: crate::System::Attribute {
        fields {
            pub _DefaultAlias_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(defaultAlias: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(defaultAlias: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
