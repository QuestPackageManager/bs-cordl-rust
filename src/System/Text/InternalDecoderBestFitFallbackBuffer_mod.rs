use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+InternalDecoderBestFitFallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "InternalDecoderBestFitFallbackBuffer", feature = "System+Text+InternalDecoderBestFitFallbackBuffer")]
    class InternalDecoderBestFitFallbackBuffer: crate::System::Text::DecoderFallbackBuffer {
        fields {
            pub _cBestFit: __il::Il2CppChar,
            pub _iCount: i32,
            pub _iSize: i32,
            pub _oFallback: __il::Gc<crate::System::Text::InternalDecoderBestFitFallback>,
        }
        methods {
            virtual(4) fn Fallback(bytesUnknown: __il::Gc<__il::Il2CppArray<u8>>, index: i32) -> bool;
            virtual(5) fn GetNextChar() -> __il::Il2CppChar;
            virtual(9) fn InternalFallback(bytes: __il::Gc<__il::Il2CppArray<u8>>, pBytes: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(fallback: __il::Gc<crate::System::Text::InternalDecoderBestFitFallback>);
            virtual(7) fn Reset();
            inst fn TryBestFit(bytesCheck: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Il2CppChar;
            inst fn _ctor(fallback: __il::Gc<crate::System::Text::InternalDecoderBestFitFallback>) = ".ctor";
            static fn get_InternalSyncObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn get_Remaining() -> i32;
        }
    }
}
