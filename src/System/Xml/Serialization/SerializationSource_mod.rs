use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+SerializationSource")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "SerializationSource", feature = "System+Xml+Serialization+SerializationSource")]
    class SerializationSource: __il::Il2CppObject, contract = SerializationSource_Methods {
        fields {
            pub includedTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub namspace: __il::Gc<__il::Il2CppString>,
            pub canBeGenerated: bool,
        }
        methods {
            inst fn BaseEquals(other: __il::Gc<crate::System::Xml::Serialization::SerializationSource>) -> bool;
            ctor fn New(namspace: __il::Gc<__il::Il2CppString>, includedTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            inst fn _ctor(namspace: __il::Gc<__il::Il2CppString>, includedTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
        }
    }
}
