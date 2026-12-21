use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyMetadataAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyMetadataAttribute", feature = "System+Reflection+AssemblyMetadataAttribute")]
    class AssemblyMetadataAttribute: crate::System::Attribute {
        fields {
            pub _Key_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Value_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
