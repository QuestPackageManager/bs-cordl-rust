use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+MonoTODOAttribute")]
cordl_type! {
    #[il2cpp("System", "MonoTODOAttribute", feature = "System+MonoTODOAttribute")]
    class MonoTODOAttribute: crate::System::Attribute {
        fields {
            pub comment: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(comment: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(comment: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
