use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+EncoderFallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "EncoderFallbackBuffer", feature = "System+Text+EncoderFallbackBuffer")]
    class EncoderFallbackBuffer: __il::Il2CppObject {
        fields {
            pub charStart: __il::Gc<__il::Il2CppObject>,
            pub charEnd: __il::Gc<__il::Il2CppObject>,
            pub encoder: __il::Gc<crate::System::Text::EncoderNLS>,
            pub setEncoder: bool,
            pub bUsedEncoder: bool,
            pub bFallingBack: bool,
            pub iRecursionCount: i32,
        }
        methods {
            virtual(5) fn Fallback__cordl_char_i32_1(charUnknownHigh: char, charUnknownLow: char, index: i32) -> bool = "Fallback";
            virtual(4) fn Fallback_i32_0(charUnknown: char, index: i32) -> bool = "Fallback";
            virtual(6) fn GetNextChar() -> char;
            virtual(10) fn InternalFallback(ch: char, chars: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn InternalGetNextChar() -> char;
            inst fn InternalInitialize(charStart: __il::Gc<__il::Il2CppObject>, charEnd: __il::Gc<__il::Il2CppObject>, encoder: __il::Gc<crate::System::Text::EncoderNLS>, setEncoder: bool);
            inst fn InternalReset();
            virtual(7) fn MovePrevious() -> bool;
            ctor fn New();
            virtual(9) fn Reset();
            inst fn ThrowLastCharRecursive(charRecursive: i32);
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_Remaining() -> i32;
        }
    }
}
