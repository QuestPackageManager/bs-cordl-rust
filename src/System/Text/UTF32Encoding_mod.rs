use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+UTF32Encoding")]
cordl_type! {
    #[il2cpp("System.Text", "UTF32Encoding", feature = "System+Text+UTF32Encoding")]
    class UTF32Encoding: crate::System::Text::Encoding {
        fields {
            pub _emitUTF32ByteOrderMark: bool,
            pub _isThrowException: bool,
            pub _bigEndian: bool,
        }
        types {
            #[cfg(feature = "System+Text+UTF32Encoding+UTF32Decoder")]
            pub UTF32Decoder = crate::System::Text::UTF32Encoding_UTF32Decoder;
        }
        methods {
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(12) fn GetByteCount_Il2CppArray_i32_i32_0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "GetByteCount";
            virtual(13) fn GetByteCount_Il2CppObject_i32_2(chars: __il::Gc<__il::Il2CppObject>, count: i32) -> i32 = "GetByteCount";
            virtual(14) fn GetByteCount_Il2CppObject_i32_EncoderNLS3(chars: __il::Gc<__il::Il2CppObject>, count: i32, encoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32 = "GetByteCount";
            virtual(11) fn GetByteCount_Il2CppString1(s: __il::Gc<__il::Il2CppString>) -> i32 = "GetByteCount";
            virtual(17) fn GetBytes_Il2CppArray_i32_Il2CppArray_i32_1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32 = "GetBytes";
            virtual(21) fn GetBytes_Il2CppObject_Il2CppObject_i32_2(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32) -> i32 = "GetBytes";
            virtual(20) fn GetBytes_Il2CppObject_Il2CppObject_i32_EncoderNLS3(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, encoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32 = "GetBytes";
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
            inst fn GetHighSurrogate(iChar: u32) -> __il::Il2CppChar;
            inst fn GetLowSurrogate(iChar: u32) -> __il::Il2CppChar;
            virtual(33) fn GetMaxByteCount(charCount: i32) -> i32;
            virtual(34) fn GetMaxCharCount(byteCount: i32) -> i32;
            virtual(6) fn GetPreamble() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(36) fn GetString(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetSurrogate(cHigh: __il::Il2CppChar, cLow: __il::Il2CppChar) -> u32;
            ctor fn New_0();
            ctor fn New__cordl_bool__cordl_bool1(bigEndian: bool, byteOrderMark: bool);
            ctor fn New__cordl_bool__cordl_bool__cordl_bool2(bigEndian: bool, byteOrderMark: bool, throwOnInvalidCharacters: bool);
            virtual(5) fn SetDefaultFallbacks();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool1(bigEndian: bool, byteOrderMark: bool) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool__cordl_bool2(bigEndian: bool, byteOrderMark: bool, throwOnInvalidCharacters: bool) = ".ctor";
            virtual(7) fn get_Preamble() -> crate::System::ReadOnlySpan_1<u8>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+UTF32Encoding+UTF32Decoder")]
cordl_type! {
    #[il2cpp("System.Text", "UTF32Encoding/UTF32Decoder", feature = "System+Text+UTF32Encoding+UTF32Decoder")]
    class UTF32Encoding_UTF32Decoder: crate::System::Text::DecoderNLS {
        fields {
            pub iChar: i32,
            pub readByteCount: i32,
        }
        methods {
            ctor fn New(encoding: __il::Gc<crate::System::Text::UTF32Encoding>);
            virtual(4) fn Reset();
            inst fn _ctor(encoding: __il::Gc<crate::System::Text::UTF32Encoding>) = ".ctor";
            virtual(14) fn get_HasState() -> bool;
        }
    }
}
