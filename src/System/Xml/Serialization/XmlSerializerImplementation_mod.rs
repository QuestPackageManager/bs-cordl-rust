use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializerImplementation")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializerImplementation", feature = "System+Xml+Serialization+XmlSerializerImplementation")]
    class XmlSerializerImplementation: __il::Il2CppObject, contract = XmlSerializerImplementation_Methods {
        methods {
            virtual(4) fn get_Writer() -> __il::Gc<crate::System::Xml::Serialization::XmlSerializationWriter>;
        }
    }
}
