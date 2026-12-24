use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlChars")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlChars", feature = "System+Data+SqlTypes+SqlChars")]
    class SqlChars: __il::Il2CppObject {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::Runtime::Serialization::ISerializable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub _rgchBuf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _lCurLen: i64,
            pub _stream: __il::Gc<crate::System::Data::SqlTypes::SqlStreamChars>,
            pub _state: crate::System::Data::SqlTypes::SqlBytesCharsState,
            pub _rgchWorkBuf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
        }
        methods {
            inst fn CopyStreamToBuffer();
            inst fn FStream() -> bool;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            ctor fn New_0();
            ctor fn New_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>);
            ctor fn New_SqlString2(value: crate::System::Data::SqlTypes::SqlString);
            inst fn SetBuffer(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>);
            inst fn SetNull();
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(r: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = ".ctor";
            inst fn _ctor_SqlString2(value: crate::System::Data::SqlTypes::SqlString) = ".ctor";
            inst fn get_Buffer() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            inst fn get_IsNull() -> bool;
            inst fn get_Length() -> i64;
            static fn get_Null() -> __il::Gc<crate::System::Data::SqlTypes::SqlChars>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
        }
    }
}
