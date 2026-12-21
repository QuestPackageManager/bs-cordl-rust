use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+DebuggerTypeProxyAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "DebuggerTypeProxyAttribute", feature = "System+Diagnostics+DebuggerTypeProxyAttribute")]
    class DebuggerTypeProxyAttribute: crate::System::Attribute {
        fields {
            pub typeName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
