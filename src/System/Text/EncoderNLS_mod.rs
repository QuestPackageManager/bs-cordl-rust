use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+EncoderNLS")]
cordl_type! {
    #[il2cpp("System.Text", "EncoderNLS", feature = "System+Text+EncoderNLS")]
    class EncoderNLS: crate::System::Text::Encoder {
        fields {
            pub _charLeftOver: __il::Il2CppChar,
            pub _encoding: __il::Gc<crate::System::Text::Encoding>,
            pub _mustFlush: bool,
            pub _throwOnOverflow: bool,
            pub _charsUsed: i32,
        }
        methods {
            inst fn ClearMustFlush();
            virtual(9) fn Convert_Il2CppArray_i32_Il2CppArray_i32_i32__cordl_bool_ByRefMut_ByRefMut0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, flush: bool, charsUsed: __il::ByRefMut<i32>, bytesUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>) = "Convert";
            virtual(10) fn Convert_Il2CppObject_Il2CppObject_i32__cordl_bool_ByRefMut_ByRefMut1(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, flush: bool, charsUsed: __il::ByRefMut<i32>, bytesUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>) = "Convert";
            virtual(5) fn GetByteCount_Il2CppArray_i32__cordl_bool0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32, flush: bool) -> i32 = "GetByteCount";
            virtual(6) fn GetByteCount_Il2CppObject__cordl_bool1(chars: __il::Gc<__il::Il2CppObject>, count: i32, flush: bool) -> i32 = "GetByteCount";
            virtual(7) fn GetBytes_Il2CppArray_i32_Il2CppArray_i32__cordl_bool0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, flush: bool) -> i32 = "GetBytes";
            virtual(8) fn GetBytes_Il2CppObject_Il2CppObject_i32__cordl_bool1(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, flush: bool) -> i32 = "GetBytes";
            ctor fn New(encoding: __il::Gc<crate::System::Text::Encoding>);
            virtual(4) fn Reset();
            inst fn _ctor(encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn get_Encoding() -> __il::Gc<crate::System::Text::Encoding>;
            virtual(11) fn get_HasState() -> bool;
            inst fn get_MustFlush() -> bool;
        }
    }
}
