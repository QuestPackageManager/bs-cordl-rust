use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DataMemberAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DataMemberAttribute", feature = "System+Runtime+Serialization+DataMemberAttribute")]
    class DataMemberAttribute: crate::System::Attribute {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub isNameSetExplicitly: bool,
            pub order: i32,
            pub isRequired: bool,
            pub emitDefaultValue: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_EmitDefaultValue() -> bool;
            inst fn get_IsNameSetExplicitly() -> bool;
            inst fn get_IsRequired() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Order() -> i32;
            inst fn set_IsRequired(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
