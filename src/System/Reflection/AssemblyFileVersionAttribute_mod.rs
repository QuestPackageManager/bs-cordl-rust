use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyFileVersionAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyFileVersionAttribute", feature = "System+Reflection+AssemblyFileVersionAttribute")]
    class AssemblyFileVersionAttribute: crate::System::Attribute {
        fields {
            pub _Version_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(version: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(version: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
