use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+TypeDependencyAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "TypeDependencyAttribute", feature = "System+Runtime+CompilerServices+TypeDependencyAttribute")]
    class TypeDependencyAttribute: crate::System::Attribute {
        fields {
            pub typeName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(typeName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(typeName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
