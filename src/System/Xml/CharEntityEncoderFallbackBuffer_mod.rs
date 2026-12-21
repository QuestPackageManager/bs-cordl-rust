use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+CharEntityEncoderFallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Xml", "CharEntityEncoderFallbackBuffer", feature = "System+Xml+CharEntityEncoderFallbackBuffer")]
    class CharEntityEncoderFallbackBuffer: crate::System::Text::EncoderFallbackBuffer {
        fields {
            pub parent: __il::Gc<crate::System::Xml::CharEntityEncoderFallback>,
            pub charEntity: __il::Gc<__il::Il2CppString>,
            pub charEntityIndex: i32,
        }
        methods {
            virtual(5) fn Fallback__cordl_char_i32_1(charUnknownHigh: char, charUnknownLow: char, index: i32) -> bool = "Fallback";
            virtual(4) fn Fallback_i32_0(charUnknown: char, index: i32) -> bool = "Fallback";
            virtual(6) fn GetNextChar() -> char;
            virtual(7) fn MovePrevious() -> bool;
            ctor fn New(parent: __il::Gc<crate::System::Xml::CharEntityEncoderFallback>);
            virtual(9) fn Reset();
            inst fn SurrogateCharToUtf32(highSurrogate: char, lowSurrogate: char) -> i32;
            inst fn _ctor(parent: __il::Gc<crate::System::Xml::CharEntityEncoderFallback>) = ".ctor";
            virtual(8) fn get_Remaining() -> i32;
        }
    }
}
