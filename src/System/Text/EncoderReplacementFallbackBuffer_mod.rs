use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+EncoderReplacementFallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "EncoderReplacementFallbackBuffer", feature = "System+Text+EncoderReplacementFallbackBuffer")]
    class EncoderReplacementFallbackBuffer: crate::System::Text::EncoderFallbackBuffer {
        fields {
            pub _strDefault: __il::Gc<__il::Il2CppString>,
            pub _fallbackCount: i32,
            pub _fallbackIndex: i32,
        }
        methods {
            virtual(5) fn Fallback_Il2CppChar_i32_1(charUnknownHigh: __il::Il2CppChar, charUnknownLow: __il::Il2CppChar, index: i32) -> bool = "Fallback";
            virtual(4) fn Fallback_i32_0(charUnknown: __il::Il2CppChar, index: i32) -> bool = "Fallback";
            virtual(6) fn GetNextChar() -> __il::Il2CppChar;
            virtual(7) fn MovePrevious() -> bool;
            ctor fn New(fallback: __il::Gc<crate::System::Text::EncoderReplacementFallback>);
            virtual(9) fn Reset();
            inst fn _ctor(fallback: __il::Gc<crate::System::Text::EncoderReplacementFallback>) = ".ctor";
            virtual(8) fn get_Remaining() -> i32;
        }
    }
}
