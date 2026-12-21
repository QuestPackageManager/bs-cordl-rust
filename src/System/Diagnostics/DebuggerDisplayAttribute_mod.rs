use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+DebuggerDisplayAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "DebuggerDisplayAttribute", feature = "System+Diagnostics+DebuggerDisplayAttribute")]
    class DebuggerDisplayAttribute: crate::System::Attribute {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub value: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Type(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
