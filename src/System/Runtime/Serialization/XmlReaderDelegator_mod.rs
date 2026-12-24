use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlReaderDelegator")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlReaderDelegator", feature = "System+Runtime+Serialization+XmlReaderDelegator")]
    class XmlReaderDelegator: __il::Il2CppObject {
        fields {
            pub reader: __il::Gc<crate::System::Xml::XmlReader>,
            pub dictionaryReader: __il::Gc<crate::System::Xml::XmlDictionaryReader>,
            pub isEndOfEmptyElement: bool,
        }
        methods {
            inst fn CheckActualArrayLength(expectedLength: i32, actualLength: i32, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn CheckExpectedArrayLength(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, arrayLength: i32);
            inst fn CreateInvalidPrimitiveTypeException(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            inst fn GetArrayLengthQuota(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) -> i32;
            inst fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn HasLineInfo() -> bool;
            inst fn IndexOfLocalName(localNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> i32;
            inst fn IsLocalName_Il2CppString0(localName: __il::Gc<__il::Il2CppString>) -> bool = "IsLocalName";
            inst fn IsLocalName_XmlDictionaryString1(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsLocalName";
            inst fn IsNamespaceURI(ns: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsNamespaceUri(ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool;
            inst fn IsStartElement_0() -> bool = "IsStartElement";
            inst fn IsStartElement_Il2CppString_Il2CppString1(localname: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool = "IsStartElement";
            inst fn IsStartElement_XmlDictionaryString_XmlDictionaryString2(localname: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsStartElement";
            inst fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            inst fn MoveToAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            inst fn MoveToAttribute_i32_2(i: i32) = "MoveToAttribute";
            inst fn MoveToContent() -> crate::System::Xml::XmlNodeType;
            inst fn MoveToElement() -> bool;
            inst fn MoveToFirstAttribute() -> bool;
            inst fn MoveToNextAttribute() -> bool;
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn ParseQualifiedName(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn Read() -> bool;
            inst fn ReadAttributeValue() -> bool;
            inst fn ReadContentAsAnyType(valueType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn ReadContentAsBase64_0() -> __il::Gc<__il::Il2CppArray<u8>> = "ReadContentAsBase64";
            inst fn ReadContentAsBase64_Il2CppString1(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "ReadContentAsBase64";
            inst fn ReadContentAsBoolean() -> bool;
            virtual(5) fn ReadContentAsChar() -> __il::Il2CppChar;
            virtual(9) fn ReadContentAsDateTime() -> crate::System::DateTime;
            inst fn ReadContentAsDecimal() -> crate::System::Decimal;
            inst fn ReadContentAsDouble() -> f64;
            inst fn ReadContentAsGuid() -> crate::System::Guid;
            inst fn ReadContentAsInt() -> i32;
            inst fn ReadContentAsLong() -> i64;
            virtual(12) fn ReadContentAsQName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn ReadContentAsShort() -> i16;
            inst fn ReadContentAsSignedByte() -> i8;
            inst fn ReadContentAsSingle() -> f32;
            inst fn ReadContentAsString() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadContentAsTimeSpan() -> crate::System::TimeSpan;
            inst fn ReadContentAsUnsignedByte() -> u8;
            inst fn ReadContentAsUnsignedInt() -> u32;
            virtual(11) fn ReadContentAsUnsignedLong() -> u64;
            inst fn ReadContentAsUnsignedShort() -> u16;
            inst fn ReadContentAsUri() -> __il::Gc<crate::System::Uri>;
            inst fn ReadElementContentAsAnyType(valueType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn ReadElementContentAsBase64() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadElementContentAsBoolean() -> bool;
            virtual(4) fn ReadElementContentAsChar() -> __il::Il2CppChar;
            virtual(8) fn ReadElementContentAsDateTime() -> crate::System::DateTime;
            inst fn ReadElementContentAsDecimal() -> crate::System::Decimal;
            inst fn ReadElementContentAsDouble() -> f64;
            inst fn ReadElementContentAsFloat() -> f32;
            inst fn ReadElementContentAsGuid() -> crate::System::Guid;
            inst fn ReadElementContentAsInt() -> i32;
            inst fn ReadElementContentAsLong() -> i64;
            inst fn ReadElementContentAsQName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn ReadElementContentAsShort() -> i16;
            inst fn ReadElementContentAsSignedByte() -> i8;
            inst fn ReadElementContentAsString() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadElementContentAsTimeSpan() -> crate::System::TimeSpan;
            inst fn ReadElementContentAsUnsignedByte() -> u8;
            inst fn ReadElementContentAsUnsignedInt() -> u32;
            virtual(10) fn ReadElementContentAsUnsignedLong() -> u64;
            inst fn ReadElementContentAsUnsignedShort() -> u16;
            inst fn ReadElementContentAsUri() -> __il::Gc<crate::System::Uri>;
            inst fn ReadEndElement();
            inst fn ReadExtensionData(valueType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::IDataNode>;
            inst fn Skip();
            inst fn ThrowConversionException(value: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<__il::Il2CppString>);
            inst fn ThrowNotAtElement();
            inst fn ToByte(value: i32) -> u8;
            inst fn ToChar(value: i32) -> __il::Il2CppChar;
            inst fn ToSByte(value: i32) -> i8;
            inst fn ToShort(value: i32) -> i16;
            inst fn ToUInt16(value: i32) -> u16;
            inst fn ToUInt32(value: i64) -> u32;
            inst fn TryReadBooleanArray(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>, arrayLength: i32, array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<bool>>>) -> bool;
            inst fn TryReadDateTimeArray(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>, arrayLength: i32, array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::DateTime>>>) -> bool;
            inst fn TryReadDecimalArray(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>, arrayLength: i32, array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::Decimal>>>) -> bool;
            inst fn TryReadDoubleArray(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>, arrayLength: i32, array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<f64>>>) -> bool;
            inst fn TryReadInt32Array(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>, arrayLength: i32, array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<i32>>>) -> bool;
            inst fn TryReadInt64Array(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>, arrayLength: i32, array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<i64>>>) -> bool;
            inst fn TryReadSingleArray(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>, arrayLength: i32, array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<f32>>>) -> bool;
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlReader>) = ".ctor";
            inst fn get_AttributeCount() -> i32;
            inst fn get_Depth() -> i32;
            inst fn get_EOF() -> bool;
            inst fn get_IsEmptyElement() -> bool;
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            inst fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Normalized() -> bool;
            inst fn get_UnderlyingExtensionDataReader() -> __il::Gc<crate::System::Runtime::Serialization::ExtensionDataReader>;
            inst fn get_UnderlyingReader() -> __il::Gc<crate::System::Xml::XmlReader>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ValueType() -> __il::Gc<crate::System::Type>;
            inst fn get_WhitespaceHandling() -> crate::System::Xml::WhitespaceHandling;
            inst fn set_Normalized(value: bool);
            inst fn set_WhitespaceHandling(value: crate::System::Xml::WhitespaceHandling);
        }
    }
}
