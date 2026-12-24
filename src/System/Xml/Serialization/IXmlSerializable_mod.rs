use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+IXmlSerializable")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "IXmlSerializable", feature = "System+Xml+Serialization+IXmlSerializable")]
    interface IXmlSerializable, contract = IXmlSerializable_Methods {
        methods {
            virtual(0) fn GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            virtual(1) fn ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>);
            virtual(2) fn WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>);
        }
    }
}
