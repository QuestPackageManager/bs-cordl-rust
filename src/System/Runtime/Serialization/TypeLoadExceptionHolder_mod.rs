use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+TypeLoadExceptionHolder")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "TypeLoadExceptionHolder", feature = "System+Runtime+Serialization+TypeLoadExceptionHolder")]
    class TypeLoadExceptionHolder: __il::Il2CppObject {
        fields {
            pub m_typeName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(typeName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(typeName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
