use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SerializationEntry")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SerializationEntry", feature = "System+Runtime+Serialization+SerializationEntry")]
    struct SerializationEntry {
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _value: __il::Gc<__il::Il2CppObject>,
            pub _type: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn _ctor(entryName: __il::Gc<__il::Il2CppString>, entryValue: __il::Gc<__il::Il2CppObject>, entryType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
