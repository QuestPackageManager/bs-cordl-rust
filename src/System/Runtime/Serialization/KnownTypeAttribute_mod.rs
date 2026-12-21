use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+KnownTypeAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "KnownTypeAttribute", feature = "System+Runtime+Serialization+KnownTypeAttribute")]
    class KnownTypeAttribute: crate::System::Attribute {
        fields {
            pub methodName: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn get_MethodName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
