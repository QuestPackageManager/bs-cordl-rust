use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebUtility")]
cordl_type! {
    #[il2cpp("System.Net", "WebUtility", feature = "System+Net+WebUtility")]
    class WebUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Net+WebUtility+UrlDecoder")]
            pub UrlDecoder = crate::System::Net::WebUtility_UrlDecoder;
        }
        methods {
            static fn GetNextUnicodeScalarValueFromUtf16Surrogate(pch: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, charsRemaining: __il::ByRefMut<i32>) -> i32;
            static fn HexToInt(h: __il::Il2CppChar) -> i32;
            static fn HtmlEncode_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "HtmlEncode";
            static fn HtmlEncode_TextWriter1(value: __il::Gc<__il::Il2CppString>, output: __il::Gc<crate::System::IO::TextWriter>) = "HtmlEncode";
            static fn IndexOfHtmlEncodingChars(s: __il::Gc<__il::Il2CppString>, startPos: i32) -> i32;
            static fn UrlDecode(encodedValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn UrlDecodeInternal(value: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>) -> __il::Gc<__il::Il2CppString>;
            static fn get_HtmlEncodeConformance() -> crate::System::Net::Configuration::UnicodeEncodingConformance;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+WebUtility+UrlDecoder")]
cordl_type! {
    #[il2cpp("System.Net", "WebUtility/UrlDecoder", feature = "System+Net+WebUtility+UrlDecoder")]
    class WebUtility_UrlDecoder: __il::Il2CppObject {
        fields {
            pub _bufferSize: i32,
            pub _numChars: i32,
            pub _charBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _numBytes: i32,
            pub _byteBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _encoding: __il::Gc<crate::System::Text::Encoding>,
        }
        methods {
            inst fn AddByte(b: u8);
            inst fn AddChar(ch: __il::Il2CppChar);
            inst fn FlushBytes();
            inst fn GetString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(bufferSize: i32, encoding: __il::Gc<crate::System::Text::Encoding>);
            inst fn _ctor(bufferSize: i32, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
        }
    }
}
