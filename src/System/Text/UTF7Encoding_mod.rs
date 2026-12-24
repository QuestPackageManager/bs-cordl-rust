use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+UTF7Encoding")]
cordl_type! {
    #[il2cpp("System.Text", "UTF7Encoding", feature = "System+Text+UTF7Encoding")]
    class UTF7Encoding: crate::System::Text::Encoding {
        fields {
            pub _base64Bytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub _base64Values: __il::Gc<__il::Il2CppArray<i8>>,
            pub _directEncode: __il::Gc<__il::Il2CppArray<bool>>,
            pub _allowOptionals: bool,
        }
        types {
            #[cfg(feature = "System+Text+UTF7Encoding+Decoder")]
            pub Decoder = crate::System::Text::UTF7Encoding_Decoder;
            #[cfg(feature = "System+Text+UTF7Encoding+DecoderUTF7Fallback")]
            pub DecoderUTF7Fallback = crate::System::Text::UTF7Encoding_DecoderUTF7Fallback;
            #[cfg(feature = "System+Text+UTF7Encoding+DecoderUTF7FallbackBuffer")]
            pub DecoderUTF7FallbackBuffer = crate::System::Text::UTF7Encoding_DecoderUTF7FallbackBuffer;
            #[cfg(feature = "System+Text+UTF7Encoding+Encoder")]
            pub Encoder = crate::System::Text::UTF7Encoding_Encoder;
        }
        methods {
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(12) fn GetByteCount_Il2CppArray_i32_i32_0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "GetByteCount";
            virtual(13) fn GetByteCount_Il2CppObject_i32_2(chars: __il::Gc<__il::Il2CppObject>, count: i32) -> i32 = "GetByteCount";
            virtual(14) fn GetByteCount_Il2CppObject_i32_EncoderNLS3(chars: __il::Gc<__il::Il2CppObject>, count: i32, baseEncoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32 = "GetByteCount";
            virtual(11) fn GetByteCount_Il2CppString1(s: __il::Gc<__il::Il2CppString>) -> i32 = "GetByteCount";
            virtual(17) fn GetBytes_Il2CppArray_i32_Il2CppArray_i32_1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32 = "GetBytes";
            virtual(21) fn GetBytes_Il2CppObject_Il2CppObject_i32_2(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32) -> i32 = "GetBytes";
            virtual(20) fn GetBytes_Il2CppObject_Il2CppObject_i32_EncoderNLS3(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, baseEncoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32 = "GetBytes";
            virtual(19) fn GetBytes_Il2CppString_i32_Il2CppArray_i32_0(s: __il::Gc<__il::Il2CppString>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32 = "GetBytes";
            virtual(22) fn GetCharCount_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32 = "GetCharCount";
            virtual(23) fn GetCharCount_Il2CppObject1(bytes: __il::Gc<__il::Il2CppObject>, count: i32) -> i32 = "GetCharCount";
            virtual(24) fn GetCharCount_Il2CppObject_DecoderNLS2(bytes: __il::Gc<__il::Il2CppObject>, count: i32, baseDecoder: __il::Gc<crate::System::Text::DecoderNLS>) -> i32 = "GetCharCount";
            virtual(26) fn GetChars_Il2CppArray_i32_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32 = "GetChars";
            virtual(27) fn GetChars_Il2CppObject_Il2CppObject_i32_1(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32) -> i32 = "GetChars";
            virtual(28) fn GetChars_Il2CppObject_Il2CppObject_i32_DecoderNLS2(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32, baseDecoder: __il::Gc<crate::System::Text::DecoderNLS>) -> i32 = "GetChars";
            virtual(31) fn GetDecoder() -> __il::Gc<crate::System::Text::Decoder>;
            virtual(32) fn GetEncoder() -> __il::Gc<crate::System::Text::Encoder>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(33) fn GetMaxByteCount(charCount: i32) -> i32;
            virtual(34) fn GetMaxCharCount(byteCount: i32) -> i32;
            virtual(36) fn GetString(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn MakeTables();
            ctor fn New_0();
            ctor fn New__cordl_bool1(allowOptionals: bool);
            virtual(5) fn SetDefaultFallbacks();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(allowOptionals: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+UTF7Encoding+Decoder")]
cordl_type! {
    #[il2cpp("System.Text", "UTF7Encoding/Decoder", feature = "System+Text+UTF7Encoding+Decoder")]
    class UTF7Encoding_Decoder: crate::System::Text::DecoderNLS {
        fields {
            pub bits: i32,
            pub bitCount: i32,
            pub firstByte: bool,
        }
        methods {
            ctor fn New(encoding: __il::Gc<crate::System::Text::UTF7Encoding>);
            virtual(4) fn Reset();
            inst fn _ctor(encoding: __il::Gc<crate::System::Text::UTF7Encoding>) = ".ctor";
            virtual(14) fn get_HasState() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+UTF7Encoding+DecoderUTF7Fallback")]
cordl_type! {
    #[il2cpp("System.Text", "UTF7Encoding/DecoderUTF7Fallback", feature = "System+Text+UTF7Encoding+DecoderUTF7Fallback")]
    class UTF7Encoding_DecoderUTF7Fallback: crate::System::Text::DecoderFallback {
        methods {
            virtual(4) fn CreateFallbackBuffer() -> __il::Gc<crate::System::Text::DecoderFallbackBuffer>;
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_MaxCharCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+UTF7Encoding+DecoderUTF7FallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "UTF7Encoding/DecoderUTF7FallbackBuffer", feature = "System+Text+UTF7Encoding+DecoderUTF7FallbackBuffer")]
    class UTF7Encoding_DecoderUTF7FallbackBuffer: crate::System::Text::DecoderFallbackBuffer {
        fields {
            pub cFallback: __il::Il2CppChar,
            pub iCount: i32,
            pub iSize: i32,
        }
        methods {
            virtual(4) fn Fallback(bytesUnknown: __il::Gc<__il::Il2CppArray<u8>>, index: i32) -> bool;
            virtual(5) fn GetNextChar() -> __il::Il2CppChar;
            virtual(9) fn InternalFallback(bytes: __il::Gc<__il::Il2CppArray<u8>>, pBytes: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(fallback: __il::Gc<crate::System::Text::UTF7Encoding_DecoderUTF7Fallback>);
            virtual(7) fn Reset();
            inst fn _ctor(fallback: __il::Gc<crate::System::Text::UTF7Encoding_DecoderUTF7Fallback>) = ".ctor";
            virtual(6) fn get_Remaining() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+UTF7Encoding+Encoder")]
cordl_type! {
    #[il2cpp("System.Text", "UTF7Encoding/Encoder", feature = "System+Text+UTF7Encoding+Encoder")]
    class UTF7Encoding_Encoder: crate::System::Text::EncoderNLS {
        fields {
            pub bits: i32,
            pub bitCount: i32,
        }
        methods {
            ctor fn New(encoding: __il::Gc<crate::System::Text::UTF7Encoding>);
            virtual(4) fn Reset();
            inst fn _ctor(encoding: __il::Gc<crate::System::Text::UTF7Encoding>) = ".ctor";
            virtual(11) fn get_HasState() -> bool;
        }
    }
}
