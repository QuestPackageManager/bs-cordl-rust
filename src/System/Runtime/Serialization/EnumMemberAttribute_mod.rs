use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+EnumMemberAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "EnumMemberAttribute", feature = "System+Runtime+Serialization+EnumMemberAttribute")]
    class EnumMemberAttribute: crate::System::Attribute {
        fields {
            pub value: __il::Gc<__il::Il2CppString>,
            pub isValueSetExplicitly: bool,
        }
        methods {
            inst fn get_IsValueSetExplicitly() -> bool;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
