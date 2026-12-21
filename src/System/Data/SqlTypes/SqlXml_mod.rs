use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlXml")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlXml", feature = "System+Data+SqlTypes+SqlXml")]
    class SqlXml: __il::Il2CppObject {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub _createSqlReaderMethodInfo: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub _fNotNull: bool,
            pub _stream: __il::Gc<crate::System::IO::Stream>,
            pub _firstCreateReader: bool,
        }
        methods {
            inst fn CreateReader() -> __il::Gc<crate::System::Xml::XmlReader>;
            static fn CreateSqlReaderDelegate() -> __il::Gc<crate::System::Func_4<__il::Gc<crate::System::IO::Stream>, __il::Gc<crate::System::Xml::XmlReaderSettings>, __il::Gc<crate::System::Xml::XmlParserContext>, __il::Gc<crate::System::Xml::XmlReader>>>;
            static fn CreateSqlXmlReader(stream: __il::Gc<crate::System::IO::Stream>, closeInput: bool, throwTargetInvocationExceptions: bool) -> __il::Gc<crate::System::Xml::XmlReader>;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            ctor fn New();
            inst fn SetNull();
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(r: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            inst fn _ctor() = ".ctor";
            static fn get_CreateSqlReaderMethodInfo() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_IsNull() -> bool;
        }
    }
}
