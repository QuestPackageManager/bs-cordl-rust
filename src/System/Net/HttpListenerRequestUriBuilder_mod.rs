use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpListenerRequestUriBuilder")]
cordl_type! {
    #[il2cpp("System.Net", "HttpListenerRequestUriBuilder", feature = "System+Net+HttpListenerRequestUriBuilder")]
    class HttpListenerRequestUriBuilder: __il::Il2CppObject {
        fields {
            pub rawUri: __il::Gc<__il::Il2CppString>,
            pub cookedUriScheme: __il::Gc<__il::Il2CppString>,
            pub cookedUriHost: __il::Gc<__il::Il2CppString>,
            pub cookedUriPath: __il::Gc<__il::Il2CppString>,
            pub cookedUriQuery: __il::Gc<__il::Il2CppString>,
            pub requestUriString: __il::Gc<crate::System::Text::StringBuilder>,
            pub rawOctets: __il::Gc<crate::System::Collections::Generic::List_1<u8>>,
            pub rawPath: __il::Gc<__il::Il2CppString>,
            pub requestUri: __il::Gc<crate::System::Uri>,
        }
        types {
            #[cfg(feature = "System+Net+HttpListenerRequestUriBuilder+EncodingType")]
            pub EncodingType = crate::System::Net::HttpListenerRequestUriBuilder_EncodingType;
            #[cfg(feature = "System+Net+HttpListenerRequestUriBuilder+ParsingResult")]
            pub ParsingResult = crate::System::Net::HttpListenerRequestUriBuilder_ParsingResult;
        }
        methods {
            inst fn AddPercentEncodedOctetToRawOctetsList(encoding: __il::Gc<crate::System::Text::Encoding>, escapedCharacter: __il::Gc<__il::Il2CppString>) -> bool;
            static fn AddSlashToAsteriskOnlyPath(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn AppendOctetsPercentEncoded(target: __il::Gc<crate::System::Text::StringBuilder>, octets: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<u8>>);
            inst fn AppendUnicodeCodePointValuePercentEncoded(codePoint: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Build() -> __il::Gc<crate::System::Uri>;
            inst fn BuildRequestUriUsingCookedPath();
            inst fn BuildRequestUriUsingRawPath_0() = "BuildRequestUriUsingRawPath";
            inst fn BuildRequestUriUsingRawPath_Encoding1(encoding: __il::Gc<crate::System::Text::Encoding>) -> crate::System::Net::HttpListenerRequestUriBuilder_ParsingResult = "BuildRequestUriUsingRawPath";
            inst fn EmptyDecodeAndAppendRawOctetsList(encoding: __il::Gc<crate::System::Text::Encoding>) -> bool;
            static fn GetEncoding(_cordl_type: crate::System::Net::HttpListenerRequestUriBuilder_EncodingType) -> __il::Gc<crate::System::Text::Encoding>;
            static fn GetOctetsAsString(octets: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn GetPath(uriString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetRequestUri(rawUri: __il::Gc<__il::Il2CppString>, cookedUriScheme: __il::Gc<__il::Il2CppString>, cookedUriHost: __il::Gc<__il::Il2CppString>, cookedUriPath: __il::Gc<__il::Il2CppString>, cookedUriQuery: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Uri>;
            inst fn LogWarning(methodName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New(rawUri: __il::Gc<__il::Il2CppString>, cookedUriScheme: __il::Gc<__il::Il2CppString>, cookedUriHost: __il::Gc<__il::Il2CppString>, cookedUriPath: __il::Gc<__il::Il2CppString>, cookedUriQuery: __il::Gc<__il::Il2CppString>);
            inst fn ParseRawPath(encoding: __il::Gc<crate::System::Text::Encoding>) -> crate::System::Net::HttpListenerRequestUriBuilder_ParsingResult;
            inst fn _ctor(rawUri: __il::Gc<__il::Il2CppString>, cookedUriScheme: __il::Gc<__il::Il2CppString>, cookedUriHost: __il::Gc<__il::Il2CppString>, cookedUriPath: __il::Gc<__il::Il2CppString>, cookedUriQuery: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+HttpListenerRequestUriBuilder+EncodingType")]
cordl_type! {
    #[il2cpp("System.Net", "HttpListenerRequestUriBuilder/EncodingType")]
    enum HttpListenerRequestUriBuilder_EncodingType: i32 {
        Primary = 0i32,
        Secondary = 1i32,
    }
}
#[cfg(feature = "cordl_class_System+Net+HttpListenerRequestUriBuilder+ParsingResult")]
cordl_type! {
    #[il2cpp("System.Net", "HttpListenerRequestUriBuilder/ParsingResult")]
    enum HttpListenerRequestUriBuilder_ParsingResult: i32 {
        EncodingError = 2i32,
        InvalidString = 1i32,
        Success = 0i32,
    }
}
