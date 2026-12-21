use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeSerializationSource")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeSerializationSource", feature = "System+Xml+Serialization+XmlTypeSerializationSource")]
    class XmlTypeSerializationSource: crate::System::Xml::Serialization::SerializationSource {
        fields {
            pub attributeOverridesHash: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub rootHash: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, attributeOverrides: __il::Gc<crate::System::Xml::Serialization::XmlAttributeOverrides>, namspace: __il::Gc<__il::Il2CppString>, includedTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, attributeOverrides: __il::Gc<crate::System::Xml::Serialization::XmlAttributeOverrides>, namspace: __il::Gc<__il::Il2CppString>, includedTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
        }
    }
}
