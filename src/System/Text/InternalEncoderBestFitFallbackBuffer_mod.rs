use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+InternalEncoderBestFitFallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "InternalEncoderBestFitFallbackBuffer", feature = "System+Text+InternalEncoderBestFitFallbackBuffer")]
    class InternalEncoderBestFitFallbackBuffer: crate::System::Text::EncoderFallbackBuffer {
        fields {
            pub _cBestFit: u16,
            pub _oFallback: __il::Gc<crate::System::Text::InternalEncoderBestFitFallback>,
            pub _iCount: i32,
            pub _iSize: i32,
        }
        methods {
            virtual(5) fn Fallback__cordl_char_i32_1(charUnknownHigh: char, charUnknownLow: char, index: i32) -> bool = "Fallback";
            virtual(4) fn Fallback_i32_0(charUnknown: char, index: i32) -> bool = "Fallback";
            virtual(6) fn GetNextChar() -> char;
            virtual(7) fn MovePrevious() -> bool;
            ctor fn New(fallback: __il::Gc<crate::System::Text::InternalEncoderBestFitFallback>);
            virtual(9) fn Reset();
            inst fn TryBestFit(cUnknown: char) -> char;
            inst fn _ctor(fallback: __il::Gc<crate::System::Text::InternalEncoderBestFitFallback>) = ".ctor";
            static fn get_InternalSyncObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn get_Remaining() -> i32;
        }
    }
}
