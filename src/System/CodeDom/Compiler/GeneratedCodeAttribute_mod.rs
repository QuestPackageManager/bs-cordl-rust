use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+CodeDom+Compiler+GeneratedCodeAttribute")]
cordl_type! {
    #[il2cpp("System.CodeDom.Compiler", "GeneratedCodeAttribute", feature = "System+CodeDom+Compiler+GeneratedCodeAttribute")]
    class GeneratedCodeAttribute: crate::System::Attribute {
        fields {
            pub tool: __il::Gc<__il::Il2CppString>,
            pub version: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(tool: __il::Gc<__il::Il2CppString>, version: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(tool: __il::Gc<__il::Il2CppString>, version: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
