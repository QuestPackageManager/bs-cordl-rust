use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+EncoderFallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "EncoderFallbackBuffer", feature = "System+Text+EncoderFallbackBuffer")]
    class EncoderFallbackBuffer: __il::Il2CppObject, contract = EncoderFallbackBuffer_Methods {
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
            abstract(5) fn Fallback_Il2CppChar_i32_1(charUnknownHigh: __il::Il2CppChar, charUnknownLow: __il::Il2CppChar, index: i32) -> bool = "Fallback";
            abstract(4) fn Fallback_i32_0(charUnknown: __il::Il2CppChar, index: i32) -> bool = "Fallback";
            abstract(6) fn GetNextChar() -> __il::Il2CppChar;
            virtual(10) fn InternalFallback(ch: __il::Il2CppChar, chars: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn InternalGetNextChar() -> __il::Il2CppChar;
            inst fn InternalInitialize(charStart: __il::Gc<__il::Il2CppObject>, charEnd: __il::Gc<__il::Il2CppObject>, encoder: __il::Gc<crate::System::Text::EncoderNLS>, setEncoder: bool);
            inst fn InternalReset();
            abstract(7) fn MovePrevious() -> bool;
            ctor fn New();
            virtual(9) fn Reset();
            inst fn ThrowLastCharRecursive(charRecursive: i32);
            inst fn _ctor() = ".ctor";
            abstract(8) fn get_Remaining() -> i32;
        }
    }
}
