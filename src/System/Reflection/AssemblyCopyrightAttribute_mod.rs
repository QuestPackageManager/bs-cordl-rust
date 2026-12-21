use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyCopyrightAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyCopyrightAttribute", feature = "System+Reflection+AssemblyCopyrightAttribute")]
    class AssemblyCopyrightAttribute: crate::System::Attribute {
        fields {
            pub _Copyright_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(copyright: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(copyright: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
