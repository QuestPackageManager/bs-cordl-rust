use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+Encoding")]
cordl_type! {
    #[il2cpp("System.Text", "Encoding", feature = "System+Text+Encoding")]
    class Encoding: __il::Il2CppObject, contract = Encoding_Methods {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub m_codePage: i32,
            pub dataItem: __il::Gc<crate::System::Globalization::CodePageDataItem>,
            pub m_deserializedFromEverett: bool,
            pub m_isReadOnly: bool,
            pub encoderFallback: __il::Gc<crate::System::Text::EncoderFallback>,
            pub decoderFallback: __il::Gc<crate::System::Text::DecoderFallback>,
        }
        types {
            #[cfg(feature = "System+Text+Encoding+DefaultDecoder")]
            pub DefaultDecoder = crate::System::Text::Encoding_DefaultDecoder;
            #[cfg(feature = "System+Text+Encoding+DefaultEncoder")]
            pub DefaultEncoder = crate::System::Text::Encoding_DefaultEncoder;
            #[cfg(feature = "System+Text+Encoding+EncodingByteBuffer")]
            pub EncodingByteBuffer = crate::System::Text::Encoding_EncodingByteBuffer;
            #[cfg(feature = "System+Text+Encoding+EncodingCharBuffer")]
            pub EncodingCharBuffer = crate::System::Text::Encoding_EncodingCharBuffer;
        }
        methods {
            virtual(10) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            static fn CreateDefaultEncoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn DeserializeEncoding(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(38) fn GetBestFitBytesToUnicodeData() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            virtual(37) fn GetBestFitUnicodeToBytesData() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            abstract(12) fn GetByteCount_Il2CppArray_i32_i32_1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "GetByteCount";
            virtual(13) fn GetByteCount_Il2CppObject_i32_2(chars: __il::Gc<__il::Il2CppObject>, count: i32) -> i32 = "GetByteCount";
            virtual(14) fn GetByteCount_Il2CppObject_i32_EncoderNLS3(chars: __il::Gc<__il::Il2CppObject>, count: i32, encoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32 = "GetByteCount";
            virtual(11) fn GetByteCount_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> i32 = "GetByteCount";
            virtual(39) fn GetByteCount_ReadOnlySpan_1_4(chars: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> i32 = "GetByteCount";
            virtual(15) fn GetBytes_Il2CppArray0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            virtual(16) fn GetBytes_Il2CppArray_i32_i32_1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            abstract(17) fn GetBytes_Il2CppArray_i32_i32_Il2CppArray_i32_2(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32 = "GetBytes";
            virtual(21) fn GetBytes_Il2CppObject_i32_Il2CppObject_i32_6(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32) -> i32 = "GetBytes";
            virtual(20) fn GetBytes_Il2CppObject_i32_Il2CppObject_i32_EncoderNLS5(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, encoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32 = "GetBytes";
            virtual(18) fn GetBytes_Il2CppString3(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            virtual(19) fn GetBytes_Il2CppString_i32_i32_Il2CppArray_i32_4(s: __il::Gc<__il::Il2CppString>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32 = "GetBytes";
            virtual(40) fn GetBytes_ReadOnlySpan_1_Span_1_7(chars: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, bytes: crate::System::Span_1<u8>) -> i32 = "GetBytes";
            abstract(22) fn GetCharCount_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32 = "GetCharCount";
            virtual(23) fn GetCharCount_Il2CppObject1(bytes: __il::Gc<__il::Il2CppObject>, count: i32) -> i32 = "GetCharCount";
            virtual(24) fn GetCharCount_Il2CppObject_DecoderNLS2(bytes: __il::Gc<__il::Il2CppObject>, count: i32, decoder: __il::Gc<crate::System::Text::DecoderNLS>) -> i32 = "GetCharCount";
            virtual(25) fn GetChars_Il2CppArray_i32_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>> = "GetChars";
            abstract(26) fn GetChars_Il2CppArray_i32_i32_Il2CppArray_i32_1(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32 = "GetChars";
            virtual(27) fn GetChars_Il2CppObject_i32_Il2CppObject_i32_2(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32) -> i32 = "GetChars";
            virtual(28) fn GetChars_Il2CppObject_i32_Il2CppObject_i32_DecoderNLS3(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32, decoder: __il::Gc<crate::System::Text::DecoderNLS>) -> i32 = "GetChars";
            virtual(29) fn GetChars_ReadOnlySpan_1_Span_1_4(bytes: crate::System::ReadOnlySpan_1<u8>, chars: crate::System::Span_1<__il::Il2CppChar>) -> i32 = "GetChars";
            inst fn GetDataItem();
            virtual(31) fn GetDecoder() -> __il::Gc<crate::System::Text::Decoder>;
            virtual(32) fn GetEncoder() -> __il::Gc<crate::System::Text::Encoder>;
            static fn GetEncoding_Il2CppString2(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::Encoding> = "GetEncoding";
            static fn GetEncoding_i32_0(codepage: i32) -> __il::Gc<crate::System::Text::Encoding> = "GetEncoding";
            static fn GetEncoding_i32_EncoderFallback_DecoderFallback1(codepage: i32, encoderFallback: __il::Gc<crate::System::Text::EncoderFallback>, decoderFallback: __il::Gc<crate::System::Text::DecoderFallback>) -> __il::Gc<crate::System::Text::Encoding> = "GetEncoding";
            virtual(2) fn GetHashCode() -> i32;
            abstract(33) fn GetMaxByteCount(charCount: i32) -> i32;
            abstract(34) fn GetMaxCharCount(byteCount: i32) -> i32;
            virtual(6) fn GetPreamble() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(35) fn GetString_Il2CppArray2(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString> = "GetString";
            virtual(36) fn GetString_Il2CppArray_i32_i32_3(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "GetString";
            inst fn GetString_Il2CppObject_i32_0(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32) -> __il::Gc<__il::Il2CppString> = "GetString";
            inst fn GetString_ReadOnlySpan_1_1(bytes: crate::System::ReadOnlySpan_1<u8>) -> __il::Gc<__il::Il2CppString> = "GetString";
            ctor fn New_0();
            ctor fn New_i32_1(codePage: i32);
            inst fn OnDeserialized_0() = "OnDeserialized";
            inst fn OnDeserialized_StreamingContext1(ctx: crate::System::Runtime::Serialization::StreamingContext) = "OnDeserialized";
            inst fn OnDeserializing_0() = "OnDeserializing";
            inst fn OnDeserializing_StreamingContext1(ctx: crate::System::Runtime::Serialization::StreamingContext) = "OnDeserializing";
            inst fn OnSerializing(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SerializeEncoding(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(5) fn SetDefaultFallbacks();
            inst fn ThrowBytesOverflow_0() = "ThrowBytesOverflow";
            inst fn ThrowBytesOverflow_EncoderNLS__cordl_bool1(encoder: __il::Gc<crate::System::Text::EncoderNLS>, nothingEncoded: bool) = "ThrowBytesOverflow";
            inst fn ThrowCharsOverflow_0() = "ThrowCharsOverflow";
            inst fn ThrowCharsOverflow_DecoderNLS__cordl_bool1(decoder: __il::Gc<crate::System::Text::DecoderNLS>, nothingDecoded: bool) = "ThrowCharsOverflow";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(codePage: i32) = ".ctor";
            static fn get_ASCII() -> __il::Gc<crate::System::Text::Encoding>;
            static fn get_BigEndianUnicode() -> __il::Gc<crate::System::Text::Encoding>;
            virtual(30) fn get_CodePage() -> i32;
            inst fn get_DecoderFallback() -> __il::Gc<crate::System::Text::DecoderFallback>;
            static fn get_Default() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn get_EncoderFallback() -> __il::Gc<crate::System::Text::EncoderFallback>;
            virtual(8) fn get_EncodingName() -> __il::Gc<__il::Il2CppString>;
            static fn get_InternalSyncObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_IsReadOnly() -> bool;
            static fn get_Latin1() -> __il::Gc<crate::System::Text::Encoding>;
            virtual(7) fn get_Preamble() -> crate::System::ReadOnlySpan_1<u8>;
            static fn get_UTF32() -> __il::Gc<crate::System::Text::Encoding>;
            static fn get_UTF7() -> __il::Gc<crate::System::Text::Encoding>;
            static fn get_UTF8() -> __il::Gc<crate::System::Text::Encoding>;
            static fn get_Unicode() -> __il::Gc<crate::System::Text::Encoding>;
            virtual(9) fn get_WebName() -> __il::Gc<__il::Il2CppString>;
            inst fn setReadOnly(value: bool);
            inst fn set_DecoderFallback(value: __il::Gc<crate::System::Text::DecoderFallback>);
            inst fn set_EncoderFallback(value: __il::Gc<crate::System::Text::EncoderFallback>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+Encoding+DefaultDecoder")]
cordl_type! {
    #[il2cpp("System.Text", "Encoding/DefaultDecoder", feature = "System+Text+Encoding+DefaultDecoder")]
    class Encoding_DefaultDecoder: crate::System::Text::Decoder {
        implements {
            crate::System::Runtime::Serialization::IObjectReference,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_encoding: __il::Gc<crate::System::Text::Encoding>,
            pub m_hasInitializedEncoding: bool,
        }
        methods {
            virtual(5) fn GetCharCount_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32 = "GetCharCount";
            virtual(6) fn GetCharCount_Il2CppArray_i32__cordl_bool1(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32, flush: bool) -> i32 = "GetCharCount";
            virtual(7) fn GetCharCount_Il2CppObject__cordl_bool2(bytes: __il::Gc<__il::Il2CppObject>, count: i32, flush: bool) -> i32 = "GetCharCount";
            virtual(8) fn GetChars_Il2CppArray_i32_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32 = "GetChars";
            virtual(9) fn GetChars_Il2CppArray_i32_Il2CppArray_i32__cordl_bool1(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, flush: bool) -> i32 = "GetChars";
            virtual(10) fn GetChars_Il2CppObject_Il2CppObject_i32__cordl_bool2(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32, flush: bool) -> i32 = "GetChars";
            inst fn GetRealObject(context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_Encoding0(encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_Encoding0(encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+Encoding+DefaultEncoder")]
cordl_type! {
    #[il2cpp("System.Text", "Encoding/DefaultEncoder", feature = "System+Text+Encoding+DefaultEncoder")]
    class Encoding_DefaultEncoder: crate::System::Text::Encoder {
        implements {
            crate::System::Runtime::Serialization::IObjectReference,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_encoding: __il::Gc<crate::System::Text::Encoding>,
            pub m_hasInitializedEncoding: bool,
            pub charLeftOver: __il::Il2CppChar,
        }
        methods {
            virtual(5) fn GetByteCount_Il2CppArray_i32__cordl_bool0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32, flush: bool) -> i32 = "GetByteCount";
            virtual(6) fn GetByteCount_Il2CppObject__cordl_bool1(chars: __il::Gc<__il::Il2CppObject>, count: i32, flush: bool) -> i32 = "GetByteCount";
            virtual(7) fn GetBytes_Il2CppArray_i32_Il2CppArray_i32__cordl_bool0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, flush: bool) -> i32 = "GetBytes";
            virtual(8) fn GetBytes_Il2CppObject_Il2CppObject_i32__cordl_bool1(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, flush: bool) -> i32 = "GetBytes";
            inst fn GetRealObject(context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_Encoding0(encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_Encoding0(encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+Encoding+EncodingByteBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "Encoding/EncodingByteBuffer", feature = "System+Text+Encoding+EncodingByteBuffer")]
    class Encoding_EncodingByteBuffer: __il::Il2CppObject {
        fields {
            pub bytes: __il::Gc<__il::Il2CppObject>,
            pub byteStart: __il::Gc<__il::Il2CppObject>,
            pub byteEnd: __il::Gc<__il::Il2CppObject>,
            pub chars: __il::Gc<__il::Il2CppObject>,
            pub charStart: __il::Gc<__il::Il2CppObject>,
            pub charEnd: __il::Gc<__il::Il2CppObject>,
            pub byteCountResult: i32,
            pub enc: __il::Gc<crate::System::Text::Encoding>,
            pub encoder: __il::Gc<crate::System::Text::EncoderNLS>,
            pub fallbackBuffer: __il::Gc<crate::System::Text::EncoderFallbackBuffer>,
        }
        methods {
            inst fn AddByte_i32_0(b: u8, moreBytesExpected: i32) -> bool = "AddByte";
            inst fn AddByte_u8_1(b1: u8) -> bool = "AddByte";
            inst fn AddByte_u8_2(b1: u8, b2: u8) -> bool = "AddByte";
            inst fn AddByte_u8_i32_3(b1: u8, b2: u8, moreBytesExpected: i32) -> bool = "AddByte";
            inst fn GetNextChar() -> __il::Il2CppChar;
            inst fn MovePrevious(bThrow: bool);
            ctor fn New(inEncoding: __il::Gc<crate::System::Text::Encoding>, inEncoder: __il::Gc<crate::System::Text::EncoderNLS>, inByteStart: __il::Gc<__il::Il2CppObject>, inByteCount: i32, inCharStart: __il::Gc<__il::Il2CppObject>, inCharCount: i32);
            inst fn _ctor(inEncoding: __il::Gc<crate::System::Text::Encoding>, inEncoder: __il::Gc<crate::System::Text::EncoderNLS>, inByteStart: __il::Gc<__il::Il2CppObject>, inByteCount: i32, inCharStart: __il::Gc<__il::Il2CppObject>, inCharCount: i32) = ".ctor";
            inst fn get_CharsUsed() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_MoreData() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+Encoding+EncodingCharBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "Encoding/EncodingCharBuffer", feature = "System+Text+Encoding+EncodingCharBuffer")]
    class Encoding_EncodingCharBuffer: __il::Il2CppObject {
        fields {
            pub chars: __il::Gc<__il::Il2CppObject>,
            pub charStart: __il::Gc<__il::Il2CppObject>,
            pub charEnd: __il::Gc<__il::Il2CppObject>,
            pub charCountResult: i32,
            pub enc: __il::Gc<crate::System::Text::Encoding>,
            pub decoder: __il::Gc<crate::System::Text::DecoderNLS>,
            pub byteStart: __il::Gc<__il::Il2CppObject>,
            pub byteEnd: __il::Gc<__il::Il2CppObject>,
            pub bytes: __il::Gc<__il::Il2CppObject>,
            pub fallbackBuffer: __il::Gc<crate::System::Text::DecoderFallbackBuffer>,
        }
        methods {
            inst fn AddChar_Il2CppChar1(ch: __il::Il2CppChar) -> bool = "AddChar";
            inst fn AddChar_i32_0(ch: __il::Il2CppChar, numBytes: i32) -> bool = "AddChar";
            inst fn AdjustBytes(count: i32);
            inst fn Fallback_Il2CppArray1(byteBuffer: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "Fallback";
            inst fn Fallback_u8_0(fallbackByte: u8) -> bool = "Fallback";
            inst fn GetNextByte() -> u8;
            ctor fn New(enc: __il::Gc<crate::System::Text::Encoding>, decoder: __il::Gc<crate::System::Text::DecoderNLS>, charStart: __il::Gc<__il::Il2CppObject>, charCount: i32, byteStart: __il::Gc<__il::Il2CppObject>, byteCount: i32);
            inst fn _ctor(enc: __il::Gc<crate::System::Text::Encoding>, decoder: __il::Gc<crate::System::Text::DecoderNLS>, charStart: __il::Gc<__il::Il2CppObject>, charCount: i32, byteStart: __il::Gc<__il::Il2CppObject>, byteCount: i32) = ".ctor";
            inst fn get_BytesUsed() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_MoreData() -> bool;
        }
    }
}
