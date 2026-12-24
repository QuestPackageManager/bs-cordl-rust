use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+UTF8Encoding")]
cordl_type! {
    #[il2cpp("System.Text", "UTF8Encoding", feature = "System+Text+UTF8Encoding")]
    class UTF8Encoding: crate::System::Text::Encoding {
        fields {
            pub _emitUTF8Identifier: bool,
            pub _isThrowException: bool,
        }
        types {
            #[cfg(feature = "System+Text+UTF8Encoding+UTF8Decoder")]
            pub UTF8Decoder = crate::System::Text::UTF8Encoding_UTF8Decoder;
            #[cfg(feature = "System+Text+UTF8Encoding+UTF8Encoder")]
            pub UTF8Encoder = crate::System::Text::UTF8Encoding_UTF8Encoder;
            #[cfg(feature = "System+Text+UTF8Encoding+UTF8EncodingSealed")]
            pub UTF8EncodingSealed = crate::System::Text::UTF8Encoding_UTF8EncodingSealed;
        }
        methods {
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn FallbackInvalidByteSequence_ByRefMut_ByRefMut0(pSrc: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, ch: i32, fallback: __il::Gc<crate::System::Text::DecoderFallbackBuffer>, pTarget: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool = "FallbackInvalidByteSequence";
            inst fn FallbackInvalidByteSequence_Il2CppObject1(pSrc: __il::Gc<__il::Il2CppObject>, ch: i32, fallback: __il::Gc<crate::System::Text::DecoderFallbackBuffer>) -> i32 = "FallbackInvalidByteSequence";
            virtual(12) fn GetByteCount_Il2CppArray_i32_i32_0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "GetByteCount";
            virtual(13) fn GetByteCount_Il2CppObject_i32_2(chars: __il::Gc<__il::Il2CppObject>, count: i32) -> i32 = "GetByteCount";
            virtual(14) fn GetByteCount_Il2CppObject_i32_EncoderNLS3(chars: __il::Gc<__il::Il2CppObject>, count: i32, baseEncoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32 = "GetByteCount";
            virtual(11) fn GetByteCount_Il2CppString1(chars: __il::Gc<__il::Il2CppString>) -> i32 = "GetByteCount";
            inst fn GetBytesUnknown(pSrc: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, ch: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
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
            virtual(6) fn GetPreamble() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(36) fn GetString(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> __il::Gc<__il::Il2CppString>;
            static fn InRange(ch: i32, start: i32, end: i32) -> bool;
            ctor fn New_0();
            ctor fn New__cordl_bool1(encoderShouldEmitUTF8Identifier: bool);
            ctor fn New__cordl_bool__cordl_bool2(encoderShouldEmitUTF8Identifier: bool, throwOnInvalidBytes: bool);
            static fn PtrDiff_Il2CppObject_Il2CppObject0(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) -> i32 = "PtrDiff";
            static fn PtrDiff_Il2CppObject_Il2CppObject1(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) -> i32 = "PtrDiff";
            virtual(5) fn SetDefaultFallbacks();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(encoderShouldEmitUTF8Identifier: bool) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool2(encoderShouldEmitUTF8Identifier: bool, throwOnInvalidBytes: bool) = ".ctor";
            virtual(7) fn get_Preamble() -> crate::System::ReadOnlySpan_1<u8>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+UTF8Encoding+UTF8Decoder")]
cordl_type! {
    #[il2cpp("System.Text", "UTF8Encoding/UTF8Decoder", feature = "System+Text+UTF8Encoding+UTF8Decoder")]
    class UTF8Encoding_UTF8Decoder: crate::System::Text::DecoderNLS {
        fields {
            pub bits: i32,
        }
        methods {
            ctor fn New(encoding: __il::Gc<crate::System::Text::UTF8Encoding>);
            virtual(4) fn Reset();
            inst fn _ctor(encoding: __il::Gc<crate::System::Text::UTF8Encoding>) = ".ctor";
            virtual(14) fn get_HasState() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+UTF8Encoding+UTF8Encoder")]
cordl_type! {
    #[il2cpp("System.Text", "UTF8Encoding/UTF8Encoder", feature = "System+Text+UTF8Encoding+UTF8Encoder")]
    class UTF8Encoding_UTF8Encoder: crate::System::Text::EncoderNLS {
        fields {
            pub surrogateChar: i32,
        }
        methods {
            ctor fn New(encoding: __il::Gc<crate::System::Text::UTF8Encoding>);
            virtual(4) fn Reset();
            inst fn _ctor(encoding: __il::Gc<crate::System::Text::UTF8Encoding>) = ".ctor";
            virtual(11) fn get_HasState() -> bool;
        }
    }
}
