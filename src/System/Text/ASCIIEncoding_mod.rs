use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+ASCIIEncoding")]
cordl_type! {
    #[il2cpp("System.Text", "ASCIIEncoding", feature = "System+Text+ASCIIEncoding")]
    class ASCIIEncoding: crate::System::Text::Encoding {
        types {
            #[cfg(feature = "System+Text+ASCIIEncoding+ASCIIEncodingSealed")]
            pub ASCIIEncodingSealed = crate::System::Text::ASCIIEncoding_ASCIIEncodingSealed;
        }
        methods {
            virtual(12) fn GetByteCount_Il2CppArray_i32_i32_0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "GetByteCount";
            virtual(13) fn GetByteCount_Il2CppObject_i32_2(chars: __il::Gc<__il::Il2CppObject>, count: i32) -> i32 = "GetByteCount";
            virtual(14) fn GetByteCount_Il2CppObject_i32_EncoderNLS3(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, encoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32 = "GetByteCount";
            virtual(11) fn GetByteCount_Il2CppString1(chars: __il::Gc<__il::Il2CppString>) -> i32 = "GetByteCount";
            virtual(17) fn GetBytes_Il2CppArray_i32_Il2CppArray_i32_1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32 = "GetBytes";
            virtual(21) fn GetBytes_Il2CppObject_Il2CppObject_i32_2(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32) -> i32 = "GetBytes";
            virtual(20) fn GetBytes_Il2CppObject_Il2CppObject_i32_EncoderNLS3(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, encoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32 = "GetBytes";
            virtual(19) fn GetBytes_Il2CppString_i32_Il2CppArray_i32_0(chars: __il::Gc<__il::Il2CppString>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32 = "GetBytes";
            virtual(22) fn GetCharCount_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32 = "GetCharCount";
            virtual(23) fn GetCharCount_Il2CppObject1(bytes: __il::Gc<__il::Il2CppObject>, count: i32) -> i32 = "GetCharCount";
            virtual(24) fn GetCharCount_Il2CppObject_DecoderNLS2(bytes: __il::Gc<__il::Il2CppObject>, count: i32, decoder: __il::Gc<crate::System::Text::DecoderNLS>) -> i32 = "GetCharCount";
            virtual(26) fn GetChars_Il2CppArray_i32_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32 = "GetChars";
            virtual(27) fn GetChars_Il2CppObject_Il2CppObject_i32_1(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32) -> i32 = "GetChars";
            virtual(28) fn GetChars_Il2CppObject_Il2CppObject_i32_DecoderNLS2(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32, decoder: __il::Gc<crate::System::Text::DecoderNLS>) -> i32 = "GetChars";
            virtual(31) fn GetDecoder() -> __il::Gc<crate::System::Text::Decoder>;
            virtual(32) fn GetEncoder() -> __il::Gc<crate::System::Text::Encoder>;
            virtual(33) fn GetMaxByteCount(charCount: i32) -> i32;
            virtual(34) fn GetMaxCharCount(byteCount: i32) -> i32;
            virtual(36) fn GetString(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(5) fn SetDefaultFallbacks();
            inst fn _ctor() = ".ctor";
        }
    }
}
