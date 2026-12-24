use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+UnicodeEncoding")]
cordl_type! {
    #[il2cpp("System.Text", "UnicodeEncoding", feature = "System+Text+UnicodeEncoding")]
    class UnicodeEncoding: crate::System::Text::Encoding {
        fields {
            pub isThrowException: bool,
            pub bigEndian: bool,
            pub byteOrderMark: bool,
        }
        types {
            #[cfg(feature = "System+Text+UnicodeEncoding+Decoder")]
            pub Decoder = crate::System::Text::UnicodeEncoding_Decoder;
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
            virtual(33) fn GetMaxByteCount(charCount: i32) -> i32;
            virtual(34) fn GetMaxCharCount(byteCount: i32) -> i32;
            virtual(6) fn GetPreamble() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(36) fn GetString(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New__cordl_bool__cordl_bool1(bigEndian: bool, byteOrderMark: bool);
            ctor fn New__cordl_bool__cordl_bool__cordl_bool2(bigEndian: bool, byteOrderMark: bool, throwOnInvalidBytes: bool);
            virtual(5) fn SetDefaultFallbacks();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool1(bigEndian: bool, byteOrderMark: bool) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool__cordl_bool2(bigEndian: bool, byteOrderMark: bool, throwOnInvalidBytes: bool) = ".ctor";
            virtual(7) fn get_Preamble() -> crate::System::ReadOnlySpan_1<u8>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+UnicodeEncoding+Decoder")]
cordl_type! {
    #[il2cpp("System.Text", "UnicodeEncoding/Decoder", feature = "System+Text+UnicodeEncoding+Decoder")]
    class UnicodeEncoding_Decoder: crate::System::Text::DecoderNLS {
        fields {
            pub lastByte: i32,
            pub lastChar: __il::Il2CppChar,
        }
        methods {
            ctor fn New(encoding: __il::Gc<crate::System::Text::UnicodeEncoding>);
            virtual(4) fn Reset();
            inst fn _ctor(encoding: __il::Gc<crate::System::Text::UnicodeEncoding>) = ".ctor";
            virtual(14) fn get_HasState() -> bool;
        }
    }
}
