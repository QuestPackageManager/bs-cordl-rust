use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlBufferReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBufferReader", feature = "System+Xml+XmlBufferReader")]
    class XmlBufferReader: __il::Il2CppObject {
        fields {
            pub reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>,
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub streamBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub offsetMin: i32,
            pub offsetMax: i32,
            pub dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>,
            pub session: __il::Gc<crate::System::Xml::XmlBinaryReaderSession>,
            pub guid: __il::Gc<__il::Il2CppArray<u8>>,
            pub offset: i32,
            pub chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub windowOffset: i32,
            pub windowOffsetMax: i32,
            pub listValue: __il::Gc<crate::System::Xml::ValueHandle>,
        }
        methods {
            inst fn Advance(count: i32);
            inst fn Close();
            inst fn Compare(offset1: i32, length1: i32, offset2: i32, length2: i32) -> i32;
            inst fn EnsureByte();
            inst fn EnsureBytes(count: i32);
            inst fn Equals2_XmlDictionaryString1(key1: i32, xmlString2: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "Equals2";
            inst fn Equals2_i32_Il2CppArray2(offset1: i32, length1: i32, buffer2: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "Equals2";
            inst fn Equals2_i32_Il2CppString5(offset1: i32, length1: i32, s2: __il::Gc<__il::Il2CppString>) -> bool = "Equals2";
            inst fn Equals2_i32_XmlBufferReader0(key1: i32, key2: i32, bufferReader2: __il::Gc<crate::System::Xml::XmlBufferReader>) -> bool = "Equals2";
            inst fn Equals2_i32_XmlBufferReader_i32_i32_3(offset1: i32, length1: i32, bufferReader2: __il::Gc<crate::System::Xml::XmlBufferReader>, offset2: i32, length2: i32) -> bool = "Equals2";
            inst fn Equals2_i32_i32_i32_4(offset1: i32, length1: i32, offset2: i32, length2: i32) -> bool = "Equals2";
            inst fn GetAmpersandCharEntity(offset: i32, length: i32) -> i32;
            inst fn GetApostropheCharEntity(offset: i32, length: i32) -> i32;
            inst fn GetBase64(srcOffset: i32, buffer: __il::Gc<__il::Il2CppArray<u8>>, dstOffset: i32, count: i32);
            inst fn GetBufferHard(count: i32, offset: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetBuffer_ByRefMut2(offset: __il::ByRefMut<i32>, offsetMax: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBuffer";
            inst fn GetBuffer_i32_0(count: i32, offset: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBuffer";
            inst fn GetBuffer_i32_ByRefMut1(count: i32, offset: __il::ByRefMut<i32>, offsetMax: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBuffer";
            inst fn GetByteHard() -> u8;
            inst fn GetByte_0() -> u8 = "GetByte";
            inst fn GetByte_i32_1(offset: i32) -> u8 = "GetByte";
            inst fn GetCharBuffer(count: i32) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            inst fn GetCharEntity(offset: i32, length: i32) -> i32;
            inst fn GetChars_i32_1(offset: i32, length: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charOffset: i32) -> i32 = "GetChars";
            inst fn GetChars_i32_i32_Il2CppArray0(offset: i32, length: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> i32 = "GetChars";
            inst fn GetDecimal(offset: i32) -> crate::System::Decimal;
            inst fn GetDecimalCharEntity(offset: i32, length: i32) -> i32;
            inst fn GetDictionaryString(key: i32) -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn GetDouble(offset: i32) -> f64;
            inst fn GetEscapedChars(offset: i32, length: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> i32;
            inst fn GetEscapedString_XmlNameTable1(offset: i32, length: i32, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<__il::Il2CppString> = "GetEscapedString";
            inst fn GetEscapedString_i32_i32_0(offset: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "GetEscapedString";
            inst fn GetGreaterThanCharEntity(offset: i32, length: i32) -> i32;
            inst fn GetGuid(offset: i32) -> crate::System::Guid;
            inst fn GetHexCharEntity(offset: i32, length: i32) -> i32;
            inst fn GetInt16(offset: i32) -> i32;
            inst fn GetInt32(offset: i32) -> i32;
            inst fn GetInt64(offset: i32) -> i64;
            inst fn GetInt8(offset: i32) -> i32;
            inst fn GetLessThanCharEntity(offset: i32, length: i32) -> i32;
            inst fn GetList(offset: i32, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn GetNodeType() -> crate::System::Xml::XmlBinaryNodeType;
            inst fn GetQuoteCharEntity(offset: i32, length: i32) -> i32;
            inst fn GetRows() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn GetSingle(offset: i32) -> f32;
            inst fn GetString_XmlNameTable1(offset: i32, length: i32, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<__il::Il2CppString> = "GetString";
            inst fn GetString_i32_i32_0(offset: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "GetString";
            inst fn GetUInt64(offset: i32) -> u64;
            inst fn GetUnicodeString(offset: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetUniqueId(offset: i32) -> __il::Gc<crate::System::Xml::UniqueId>;
            inst fn InsertBytes(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn IsAttrChar(ch: i32) -> bool;
            inst fn IsWhitespaceKey(key: i32) -> bool;
            inst fn IsWhitespaceUTF8(offset: i32, length: i32) -> bool;
            inst fn IsWhitespaceUnicode(offset: i32, length: i32) -> bool;
            ctor fn New_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_XmlDictionaryReader0(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            inst fn ReadBytes(count: i32) -> i32;
            inst fn ReadDateTime() -> crate::System::DateTime;
            inst fn ReadDecimal() -> crate::System::Decimal;
            inst fn ReadDictionaryKey() -> i32;
            inst fn ReadDouble() -> f64;
            inst fn ReadGuid() -> crate::System::Guid;
            inst fn ReadInt16() -> i32;
            inst fn ReadInt32() -> i32;
            inst fn ReadInt64() -> i64;
            inst fn ReadInt8() -> i32;
            inst fn ReadList(value: __il::Gc<crate::System::Xml::ValueHandle>);
            inst fn ReadMultiByteUInt31() -> i32;
            inst fn ReadQName(value: __il::Gc<crate::System::Xml::ValueHandle>);
            inst fn ReadSingle() -> f32;
            inst fn ReadTimeSpan() -> crate::System::TimeSpan;
            inst fn ReadUInt16() -> i32;
            inst fn ReadUInt31() -> i32;
            inst fn ReadUInt8() -> i32;
            inst fn ReadUTF8String(length: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadUnicodeValue(value: __il::Gc<crate::System::Xml::ValueHandle>, length: i32);
            inst fn ReadValue_ValueHandle_ValueHandleType_i32_1(value: __il::Gc<crate::System::Xml::ValueHandle>, _cordl_type: crate::System::Xml::ValueHandleType, length: i32) = "ReadValue";
            inst fn ReadValue_XmlBinaryNodeType_ValueHandle0(nodeType: crate::System::Xml::XmlBinaryNodeType, value: __il::Gc<crate::System::Xml::ValueHandle>) = "ReadValue";
            inst fn SetBuffer_IXmlDictionary_XmlBinaryReaderSession0(stream: __il::Gc<crate::System::IO::Stream>, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, session: __il::Gc<crate::System::Xml::XmlBinaryReaderSession>) = "SetBuffer";
            inst fn SetBuffer_Il2CppArray_i32_i32_IXmlDictionary_XmlBinaryReaderSession1(stream: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, session: __il::Gc<crate::System::Xml::XmlBinaryReaderSession>) = "SetBuffer";
            inst fn SetWindow(windowOffset: i32, windowLength: i32);
            inst fn SkipByte();
            inst fn SkipNodeType();
            inst fn TryEnsureByte() -> bool;
            inst fn TryEnsureBytes(count: i32) -> bool;
            inst fn UnsafeReadArray_Il2CppObject0(dst: __il::Gc<__il::Il2CppObject>, dstMax: __il::Gc<__il::Il2CppObject>) = "UnsafeReadArray";
            inst fn UnsafeReadArray_i32_1(dst: __il::Gc<__il::Il2CppObject>, length: i32) = "UnsafeReadArray";
            inst fn _ctor_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_XmlDictionaryReader0(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>) = ".ctor";
            inst fn get_Buffer() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn get_Empty() -> __il::Gc<crate::System::Xml::XmlBufferReader>;
            inst fn get_EndOfFile() -> bool;
            inst fn get_IsStreamed() -> bool;
            inst fn get_Offset() -> i32;
            inst fn set_Offset(value: i32);
        }
    }
}
