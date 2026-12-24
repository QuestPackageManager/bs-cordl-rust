use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+EncodingProvider")]
cordl_type! {
    #[il2cpp("System.Text", "EncodingProvider", feature = "System+Text+EncodingProvider")]
    class EncodingProvider: __il::Il2CppObject, contract = EncodingProvider_Methods {
        methods {
            static fn GetEncodingFromProvider_Il2CppString1(encodingName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::Encoding> = "GetEncodingFromProvider";
            static fn GetEncodingFromProvider_i32_0(codepage: i32) -> __il::Gc<crate::System::Text::Encoding> = "GetEncodingFromProvider";
            static fn GetEncodingFromProvider_i32_EncoderFallback_DecoderFallback2(codepage: i32, enc: __il::Gc<crate::System::Text::EncoderFallback>, dec: __il::Gc<crate::System::Text::DecoderFallback>) -> __il::Gc<crate::System::Text::Encoding> = "GetEncodingFromProvider";
            abstract(4) fn GetEncoding_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::Encoding> = "GetEncoding";
            abstract(5) fn GetEncoding_i32_1(codepage: i32) -> __il::Gc<crate::System::Text::Encoding> = "GetEncoding";
            virtual(6) fn GetEncoding_i32_EncoderFallback_DecoderFallback2(codepage: i32, encoderFallback: __il::Gc<crate::System::Text::EncoderFallback>, decoderFallback: __il::Gc<crate::System::Text::DecoderFallback>) -> __il::Gc<crate::System::Text::Encoding> = "GetEncoding";
        }
    }
}
