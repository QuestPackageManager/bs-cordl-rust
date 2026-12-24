use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+Encoder")]
cordl_type! {
    #[il2cpp("System.Text", "Encoder", feature = "System+Text+Encoder")]
    class Encoder: __il::Il2CppObject, contract = Encoder_Methods {
        fields {
            pub _fallback: __il::Gc<crate::System::Text::EncoderFallback>,
            pub _fallbackBuffer: __il::Gc<crate::System::Text::EncoderFallbackBuffer>,
        }
        methods {
            virtual(9) fn Convert_Il2CppArray_i32_Il2CppArray_i32_i32__cordl_bool_ByRefMut_ByRefMut0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, flush: bool, charsUsed: __il::ByRefMut<i32>, bytesUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>) = "Convert";
            virtual(10) fn Convert_Il2CppObject_Il2CppObject_i32__cordl_bool_ByRefMut_ByRefMut1(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, flush: bool, charsUsed: __il::ByRefMut<i32>, bytesUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>) = "Convert";
            abstract(5) fn GetByteCount_Il2CppArray_i32__cordl_bool0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32, flush: bool) -> i32 = "GetByteCount";
            virtual(6) fn GetByteCount_Il2CppObject__cordl_bool1(chars: __il::Gc<__il::Il2CppObject>, count: i32, flush: bool) -> i32 = "GetByteCount";
            abstract(7) fn GetBytes_Il2CppArray_i32_Il2CppArray_i32__cordl_bool0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, flush: bool) -> i32 = "GetBytes";
            virtual(8) fn GetBytes_Il2CppObject_Il2CppObject_i32__cordl_bool1(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, flush: bool) -> i32 = "GetBytes";
            ctor fn New();
            virtual(4) fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_Fallback() -> __il::Gc<crate::System::Text::EncoderFallback>;
            inst fn get_FallbackBuffer() -> __il::Gc<crate::System::Text::EncoderFallbackBuffer>;
            inst fn get_InternalHasFallbackBuffer() -> bool;
        }
    }
}
