use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+CookieTokenizer")]
cordl_type! {
    #[il2cpp("System.Net", "CookieTokenizer", feature = "System+Net+CookieTokenizer")]
    class CookieTokenizer: __il::Il2CppObject {
        fields {
            pub m_eofCookie: bool,
            pub m_index: i32,
            pub m_length: i32,
            pub m_name: __il::Gc<__il::Il2CppString>,
            pub m_quoted: bool,
            pub m_start: i32,
            pub m_token: crate::System::Net::CookieToken,
            pub m_tokenLength: i32,
            pub m_tokenStream: __il::Gc<__il::Il2CppString>,
            pub m_value: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Net+CookieTokenizer+RecognizedAttribute")]
            pub RecognizedAttribute = crate::System::Net::CookieTokenizer_RecognizedAttribute;
        }
        methods {
            inst fn Extract() -> __il::Gc<__il::Il2CppString>;
            inst fn FindNext(ignoreComma: bool, ignoreEquals: bool) -> crate::System::Net::CookieToken;
            ctor fn New(tokenStream: __il::Gc<__il::Il2CppString>);
            inst fn Next(first: bool, parseResponseCookies: bool) -> crate::System::Net::CookieToken;
            inst fn Reset();
            inst fn TokenFromName(parseResponseCookies: bool) -> crate::System::Net::CookieToken;
            inst fn _ctor(tokenStream: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_EndOfCookie() -> bool;
            inst fn get_Eof() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Quoted() -> bool;
            inst fn get_Token() -> crate::System::Net::CookieToken;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_EndOfCookie(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Quoted(value: bool);
            inst fn set_Token(value: crate::System::Net::CookieToken);
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+CookieTokenizer+RecognizedAttribute")]
cordl_type! {
    #[il2cpp("System.Net", "CookieTokenizer/RecognizedAttribute", feature = "System+Net+CookieTokenizer+RecognizedAttribute")]
    struct CookieTokenizer_RecognizedAttribute {
        fields {
            pub m_name: __il::Gc<__il::Il2CppString>,
            pub m_token: crate::System::Net::CookieToken,
        }
        methods {
            inst fn IsEqualTo(value: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, token: crate::System::Net::CookieToken) = ".ctor";
            inst fn get_Token() -> crate::System::Net::CookieToken;
        }
    }
}
