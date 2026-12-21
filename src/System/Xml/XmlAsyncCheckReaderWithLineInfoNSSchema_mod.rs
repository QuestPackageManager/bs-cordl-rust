use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlAsyncCheckReaderWithLineInfoNSSchema")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlAsyncCheckReaderWithLineInfoNSSchema", feature = "System+Xml+XmlAsyncCheckReaderWithLineInfoNSSchema")]
    class XmlAsyncCheckReaderWithLineInfoNSSchema: crate::System::Xml::XmlAsyncCheckReaderWithLineInfoNS {
        implements {
            crate::System::Xml::Schema::IXmlSchemaInfo,
        }
        fields {
            pub readerAsIXmlSchemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>,
        }
        methods {
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_IsDefault() -> bool = "System.Xml.Schema.IXmlSchemaInfo.get_IsDefault";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_IsNil() -> bool = "System.Xml.Schema.IXmlSchemaInfo.get_IsNil";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_MemberType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType> = "System.Xml.Schema.IXmlSchemaInfo.get_MemberType";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_SchemaAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute> = "System.Xml.Schema.IXmlSchemaInfo.get_SchemaAttribute";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_SchemaElement() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement> = "System.Xml.Schema.IXmlSchemaInfo.get_SchemaElement";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_SchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType> = "System.Xml.Schema.IXmlSchemaInfo.get_SchemaType";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_Validity() -> crate::System::Xml::Schema::XmlSchemaValidity = "System.Xml.Schema.IXmlSchemaInfo.get_Validity";
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlReader>) = ".ctor";
        }
    }
}
