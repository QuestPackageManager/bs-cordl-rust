use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlBytes")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlBytes", feature = "System+Data+SqlTypes+SqlBytes")]
    class SqlBytes: __il::Il2CppObject {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::Runtime::Serialization::ISerializable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub _rgbBuf: __il::Gc<__il::Il2CppArray<u8>>,
            pub _lCurLen: i64,
            pub _stream: __il::Gc<crate::System::IO::Stream>,
            pub _state: crate::System::Data::SqlTypes::SqlBytesCharsState,
            pub _rgbWorkBuf: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn CopyStreamToBuffer();
            inst fn FStream() -> bool;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            ctor fn New_0();
            ctor fn New_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_SqlBinary2(value: crate::System::Data::SqlTypes::SqlBinary);
            inst fn SetBuffer(buffer: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn SetNull();
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(r: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_SqlBinary2(value: crate::System::Data::SqlTypes::SqlBinary) = ".ctor";
            inst fn get_Buffer() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_IsNull() -> bool;
            inst fn get_Length() -> i64;
            static fn get_Null() -> __il::Gc<crate::System::Data::SqlTypes::SqlBytes>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
