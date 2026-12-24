use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+DecoderExceptionFallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "DecoderExceptionFallbackBuffer", feature = "System+Text+DecoderExceptionFallbackBuffer")]
    class DecoderExceptionFallbackBuffer: crate::System::Text::DecoderFallbackBuffer {
        methods {
            virtual(4) fn Fallback(bytesUnknown: __il::Gc<__il::Il2CppArray<u8>>, index: i32) -> bool;
            virtual(5) fn GetNextChar() -> __il::Il2CppChar;
            ctor fn New();
            inst fn Throw(bytesUnknown: __il::Gc<__il::Il2CppArray<u8>>, index: i32);
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_Remaining() -> i32;
        }
    }
}
