use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlWriterDelegator")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlWriterDelegator", feature = "System+Runtime+Serialization+XmlWriterDelegator")]
    class XmlWriterDelegator: __il::Il2CppObject {
        fields {
            pub writer: __il::Gc<crate::System::Xml::XmlWriter>,
            pub dictionaryWriter: __il::Gc<crate::System::Xml::XmlDictionaryWriter>,
            pub depth: i32,
            pub prefixes: i32,
        }
        methods {
            inst fn CreateInvalidPrimitiveTypeException(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            inst fn Flush();
            inst fn LookupPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn WriteAnyType_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "WriteAnyType";
            inst fn WriteAnyType_Type1(value: __il::Gc<__il::Il2CppObject>, valueType: __il::Gc<crate::System::Type>) = "WriteAnyType";
            inst fn WriteAttributeBool(prefix: __il::Gc<__il::Il2CppString>, attrName: __il::Gc<crate::System::Xml::XmlDictionaryString>, attrNs: __il::Gc<crate::System::Xml::XmlDictionaryString>, value: bool);
            inst fn WriteAttributeBoolValue(value: bool);
            inst fn WriteAttributeInt(prefix: __il::Gc<__il::Il2CppString>, attrName: __il::Gc<crate::System::Xml::XmlDictionaryString>, attrNs: __il::Gc<crate::System::Xml::XmlDictionaryString>, value: i32);
            inst fn WriteAttributeIntValue(value: i32);
            inst fn WriteAttributeQualifiedNameValue_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteAttributeQualifiedNameValue";
            inst fn WriteAttributeQualifiedNameValue_XmlDictionaryString_XmlDictionaryString1(name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteAttributeQualifiedNameValue";
            inst fn WriteAttributeQualifiedName_Il2CppString_Il2CppString0(attrPrefix: __il::Gc<__il::Il2CppString>, attrName: __il::Gc<crate::System::Xml::XmlDictionaryString>, attrNs: __il::Gc<crate::System::Xml::XmlDictionaryString>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteAttributeQualifiedName";
            inst fn WriteAttributeQualifiedName_XmlDictionaryString_XmlDictionaryString1(attrPrefix: __il::Gc<__il::Il2CppString>, attrName: __il::Gc<crate::System::Xml::XmlDictionaryString>, attrNs: __il::Gc<crate::System::Xml::XmlDictionaryString>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteAttributeQualifiedName";
            inst fn WriteAttributeStringValue_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = "WriteAttributeStringValue";
            inst fn WriteAttributeStringValue_XmlDictionaryString1(value: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteAttributeStringValue";
            inst fn WriteAttributeString_Il2CppString_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteAttributeString";
            inst fn WriteAttributeString_XmlDictionaryString_XmlDictionaryString_Il2CppString1(prefix: __il::Gc<__il::Il2CppString>, attrName: __il::Gc<crate::System::Xml::XmlDictionaryString>, attrNs: __il::Gc<crate::System::Xml::XmlDictionaryString>, value: __il::Gc<__il::Il2CppString>) = "WriteAttributeString";
            inst fn WriteAttributeString_XmlDictionaryString_XmlDictionaryString_XmlDictionaryString2(prefix: __il::Gc<__il::Il2CppString>, attrName: __il::Gc<crate::System::Xml::XmlDictionaryString>, attrNs: __il::Gc<crate::System::Xml::XmlDictionaryString>, value: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteAttributeString";
            virtual(12) fn WriteBase64(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn WriteBooleanArray(value: __il::Gc<__il::Il2CppArray<bool>>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn WriteBoolean_XmlDictionaryString_XmlDictionaryString1(value: bool, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteBoolean";
            virtual(5) fn WriteBoolean__cordl_bool0(value: bool) = "WriteBoolean";
            virtual(19) fn WriteChar_Il2CppChar0(value: __il::Il2CppChar) = "WriteChar";
            inst fn WriteChar_XmlDictionaryString_XmlDictionaryString1(value: __il::Il2CppChar, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteChar";
            inst fn WriteDateTimeArray(value: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(6) fn WriteDateTime_DateTime0(value: crate::System::DateTime) = "WriteDateTime";
            inst fn WriteDateTime_XmlDictionaryString_XmlDictionaryString1(value: crate::System::DateTime, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteDateTime";
            inst fn WriteDecimalArray(value: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(7) fn WriteDecimal_Decimal0(value: crate::System::Decimal) = "WriteDecimal";
            inst fn WriteDecimal_XmlDictionaryString_XmlDictionaryString1(value: crate::System::Decimal, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteDecimal";
            inst fn WriteDoubleArray(value: __il::Gc<__il::Il2CppArray<f64>>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn WriteDouble_XmlDictionaryString_XmlDictionaryString1(value: f64, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteDouble";
            virtual(8) fn WriteDouble_f64_0(value: f64) = "WriteDouble";
            inst fn WriteEndAttribute();
            inst fn WriteEndElement();
            inst fn WriteEndElementPrimitive();
            inst fn WriteExtensionData(dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>);
            inst fn WriteFloat_XmlDictionaryString_XmlDictionaryString1(value: f32, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteFloat";
            virtual(11) fn WriteFloat_f32_0(value: f32) = "WriteFloat";
            inst fn WriteGuid_Guid0(value: crate::System::Guid) = "WriteGuid";
            inst fn WriteGuid_XmlDictionaryString_XmlDictionaryString1(value: crate::System::Guid, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteGuid";
            inst fn WriteInt32Array(value: __il::Gc<__il::Il2CppArray<i32>>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn WriteInt64Array(value: __il::Gc<__il::Il2CppArray<i64>>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn WriteInt_XmlDictionaryString_XmlDictionaryString1(value: i32, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteInt";
            virtual(9) fn WriteInt_i32_0(value: i32) = "WriteInt";
            inst fn WriteLong_XmlDictionaryString_XmlDictionaryString1(value: i64, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteLong";
            virtual(10) fn WriteLong_i64_0(value: i64) = "WriteLong";
            inst fn WriteNamespaceDecl(ns: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(20) fn WriteQName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn WriteQualifiedName_Il2CppString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteQualifiedName";
            inst fn WriteQualifiedName_XmlDictionaryString_XmlDictionaryString1(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteQualifiedName";
            inst fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteRaw";
            inst fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            inst fn WriteShort_XmlDictionaryString_XmlDictionaryString1(value: i16, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteShort";
            virtual(13) fn WriteShort_i16_0(value: i16) = "WriteShort";
            inst fn WriteSignedByte_XmlDictionaryString_XmlDictionaryString1(value: i8, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteSignedByte";
            virtual(15) fn WriteSignedByte_i8_0(value: i8) = "WriteSignedByte";
            inst fn WriteSingleArray(value: __il::Gc<__il::Il2CppArray<f32>>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn WriteStartAttribute_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteStartAttribute";
            inst fn WriteStartAttribute_XmlDictionaryString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartAttribute";
            inst fn WriteStartElementPrimitive(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn WriteStartElement_Il2CppString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            virtual(4) fn WriteStartElement_Il2CppString_Il2CppString_Il2CppString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            inst fn WriteStartElement_Il2CppString_XmlDictionaryString_XmlDictionaryString3(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartElement";
            inst fn WriteStartElement_XmlDictionaryString_XmlDictionaryString2(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartElement";
            inst fn WriteString(value: __il::Gc<__il::Il2CppString>);
            inst fn WriteTimeSpan_TimeSpan0(value: crate::System::TimeSpan) = "WriteTimeSpan";
            inst fn WriteTimeSpan_XmlDictionaryString_XmlDictionaryString1(value: crate::System::TimeSpan, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteTimeSpan";
            inst fn WriteUnsignedByte_XmlDictionaryString_XmlDictionaryString1(value: u8, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteUnsignedByte";
            virtual(14) fn WriteUnsignedByte_u8_0(value: u8) = "WriteUnsignedByte";
            inst fn WriteUnsignedInt_XmlDictionaryString_XmlDictionaryString1(value: u32, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteUnsignedInt";
            virtual(16) fn WriteUnsignedInt_u32_0(value: u32) = "WriteUnsignedInt";
            inst fn WriteUnsignedLong_XmlDictionaryString_XmlDictionaryString1(value: u64, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteUnsignedLong";
            virtual(17) fn WriteUnsignedLong_u64_0(value: u64) = "WriteUnsignedLong";
            inst fn WriteUnsignedShort_XmlDictionaryString_XmlDictionaryString1(value: u16, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteUnsignedShort";
            virtual(18) fn WriteUnsignedShort_u16_0(value: u16) = "WriteUnsignedShort";
            inst fn WriteUri(value: __il::Gc<crate::System::Uri>);
            inst fn WriteXmlnsAttribute_Il2CppString1(ns: __il::Gc<__il::Il2CppString>) = "WriteXmlnsAttribute";
            inst fn WriteXmlnsAttribute_Il2CppString_XmlDictionaryString2(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteXmlnsAttribute";
            inst fn WriteXmlnsAttribute_XmlDictionaryString0(ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteXmlnsAttribute";
            inst fn _ctor(writer: __il::Gc<crate::System::Xml::XmlWriter>) = ".ctor";
            inst fn get_WriteState() -> crate::System::Xml::WriteState;
            inst fn get_Writer() -> __il::Gc<crate::System::Xml::XmlWriter>;
            inst fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
