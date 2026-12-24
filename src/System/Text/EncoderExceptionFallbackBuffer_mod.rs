use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+EncoderExceptionFallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "EncoderExceptionFallbackBuffer", feature = "System+Text+EncoderExceptionFallbackBuffer")]
    class EncoderExceptionFallbackBuffer: crate::System::Text::EncoderFallbackBuffer {
        methods {
            virtual(5) fn Fallback_Il2CppChar_i32_1(charUnknownHigh: __il::Il2CppChar, charUnknownLow: __il::Il2CppChar, index: i32) -> bool = "Fallback";
            virtual(4) fn Fallback_i32_0(charUnknown: __il::Il2CppChar, index: i32) -> bool = "Fallback";
            virtual(6) fn GetNextChar() -> __il::Il2CppChar;
            virtual(7) fn MovePrevious() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_Remaining() -> i32;
        }
    }
}
