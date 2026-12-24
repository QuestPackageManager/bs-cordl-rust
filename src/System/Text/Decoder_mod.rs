use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+Decoder")]
cordl_type! {
    #[il2cpp("System.Text", "Decoder", feature = "System+Text+Decoder")]
    class Decoder: __il::Il2CppObject, contract = Decoder_Methods {
        fields {
            pub _fallback: __il::Gc<crate::System::Text::DecoderFallback>,
            pub _fallbackBuffer: __il::Gc<crate::System::Text::DecoderFallbackBuffer>,
        }
        methods {
            virtual(12) fn Convert_Il2CppArray_i32_Il2CppArray_i32_i32__cordl_bool_ByRefMut_ByRefMut0(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, flush: bool, bytesUsed: __il::ByRefMut<i32>, charsUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>) = "Convert";
            virtual(13) fn Convert_Il2CppObject_Il2CppObject_i32__cordl_bool_ByRefMut_ByRefMut1(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32, flush: bool, bytesUsed: __il::ByRefMut<i32>, charsUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>) = "Convert";
            abstract(5) fn GetCharCount_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32 = "GetCharCount";
            virtual(6) fn GetCharCount_Il2CppArray_i32__cordl_bool1(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32, flush: bool) -> i32 = "GetCharCount";
            virtual(7) fn GetCharCount_Il2CppObject__cordl_bool2(bytes: __il::Gc<__il::Il2CppObject>, count: i32, flush: bool) -> i32 = "GetCharCount";
            abstract(8) fn GetChars_Il2CppArray_i32_i32_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32 = "GetChars";
            virtual(9) fn GetChars_Il2CppArray_i32_i32_Il2CppArray_i32__cordl_bool1(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, flush: bool) -> i32 = "GetChars";
            virtual(10) fn GetChars_Il2CppObject_i32_Il2CppObject_i32__cordl_bool2(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32, flush: bool) -> i32 = "GetChars";
            virtual(11) fn GetChars_ReadOnlySpan_1_Span_1__cordl_bool3(bytes: crate::System::ReadOnlySpan_1<u8>, chars: crate::System::Span_1<__il::Il2CppChar>, flush: bool) -> i32 = "GetChars";
            ctor fn New();
            virtual(4) fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_Fallback() -> __il::Gc<crate::System::Text::DecoderFallback>;
            inst fn get_FallbackBuffer() -> __il::Gc<crate::System::Text::DecoderFallbackBuffer>;
            inst fn get_InternalHasFallbackBuffer() -> bool;
        }
    }
}
