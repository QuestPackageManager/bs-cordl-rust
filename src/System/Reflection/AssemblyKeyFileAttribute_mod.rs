use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyKeyFileAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyKeyFileAttribute", feature = "System+Reflection+AssemblyKeyFileAttribute")]
    class AssemblyKeyFileAttribute: crate::System::Attribute {
        fields {
            pub _KeyFile_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(keyFile: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(keyFile: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
