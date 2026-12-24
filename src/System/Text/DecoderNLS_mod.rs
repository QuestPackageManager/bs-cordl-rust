use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+DecoderNLS")]
cordl_type! {
    #[il2cpp("System.Text", "DecoderNLS", feature = "System+Text+DecoderNLS")]
    class DecoderNLS: crate::System::Text::Decoder {
        fields {
            pub _encoding: __il::Gc<crate::System::Text::Encoding>,
            pub _mustFlush: bool,
            pub _throwOnOverflow: bool,
            pub _bytesUsed: i32,
        }
        methods {
            inst fn ClearMustFlush();
            virtual(12) fn Convert_Il2CppArray_i32_Il2CppArray_i32_i32__cordl_bool_ByRefMut_ByRefMut0(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, flush: bool, bytesUsed: __il::ByRefMut<i32>, charsUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>) = "Convert";
            virtual(13) fn Convert_Il2CppObject_Il2CppObject_i32__cordl_bool_ByRefMut_ByRefMut1(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32, flush: bool, bytesUsed: __il::ByRefMut<i32>, charsUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>) = "Convert";
            virtual(5) fn GetCharCount_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32 = "GetCharCount";
            virtual(6) fn GetCharCount_Il2CppArray_i32__cordl_bool1(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32, flush: bool) -> i32 = "GetCharCount";
            virtual(7) fn GetCharCount_Il2CppObject__cordl_bool2(bytes: __il::Gc<__il::Il2CppObject>, count: i32, flush: bool) -> i32 = "GetCharCount";
            virtual(8) fn GetChars_Il2CppArray_i32_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32 = "GetChars";
            virtual(9) fn GetChars_Il2CppArray_i32_Il2CppArray_i32__cordl_bool1(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, flush: bool) -> i32 = "GetChars";
            virtual(10) fn GetChars_Il2CppObject_Il2CppObject_i32__cordl_bool2(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32, flush: bool) -> i32 = "GetChars";
            ctor fn New(encoding: __il::Gc<crate::System::Text::Encoding>);
            virtual(4) fn Reset();
            inst fn _ctor(encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            virtual(14) fn get_HasState() -> bool;
            inst fn get_MustFlush() -> bool;
        }
    }
}
