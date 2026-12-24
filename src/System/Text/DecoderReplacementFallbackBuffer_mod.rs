use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+DecoderReplacementFallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "DecoderReplacementFallbackBuffer", feature = "System+Text+DecoderReplacementFallbackBuffer")]
    class DecoderReplacementFallbackBuffer: crate::System::Text::DecoderFallbackBuffer {
        fields {
            pub _strDefault: __il::Gc<__il::Il2CppString>,
            pub _fallbackCount: i32,
            pub _fallbackIndex: i32,
        }
        methods {
            virtual(4) fn Fallback(bytesUnknown: __il::Gc<__il::Il2CppArray<u8>>, index: i32) -> bool;
            virtual(5) fn GetNextChar() -> __il::Il2CppChar;
            virtual(9) fn InternalFallback(bytes: __il::Gc<__il::Il2CppArray<u8>>, pBytes: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(fallback: __il::Gc<crate::System::Text::DecoderReplacementFallback>);
            virtual(7) fn Reset();
            inst fn _ctor(fallback: __il::Gc<crate::System::Text::DecoderReplacementFallback>) = ".ctor";
            virtual(6) fn get_Remaining() -> i32;
        }
    }
}
