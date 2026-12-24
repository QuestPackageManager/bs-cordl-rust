use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Lexer")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Lexer", feature = "System+Net+Http+Headers+Lexer")]
    class Lexer: __il::Il2CppObject {
        fields {
            pub s: __il::Gc<__il::Il2CppString>,
            pub pos: i32,
        }
        methods {
            inst fn EatChar();
            inst fn GetQuotedStringValue(start: crate::System::Net::Http::Headers::Token) -> __il::Gc<__il::Il2CppString>;
            inst fn GetRemainingStringValue(position: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetStringValue_Token0(token: crate::System::Net::Http::Headers::Token) -> __il::Gc<__il::Il2CppString> = "GetStringValue";
            inst fn GetStringValue_Token1(start: crate::System::Net::Http::Headers::Token, end: crate::System::Net::Http::Headers::Token) -> __il::Gc<__il::Il2CppString> = "GetStringValue";
            inst fn IsStarStringValue(token: crate::System::Net::Http::Headers::Token) -> bool;
            static fn IsValidCharacter(input: __il::Il2CppChar) -> bool;
            static fn IsValidToken(input: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(stream: __il::Gc<__il::Il2CppString>);
            inst fn PeekChar() -> i32;
            inst fn Scan(recognizeDash: bool) -> crate::System::Net::Http::Headers::Token;
            inst fn ScanCommentOptional(value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, readToken: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            static fn TryGetDateValue_Il2CppString1(text: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool = "TryGetDateValue";
            inst fn TryGetDateValue_Token0(token: crate::System::Net::Http::Headers::Token, value: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool = "TryGetDateValue";
            inst fn TryGetDoubleValue(token: crate::System::Net::Http::Headers::Token, value: __il::ByRefMut<f64>) -> bool;
            inst fn TryGetNumericValue_Token_ByRefMut0(token: crate::System::Net::Http::Headers::Token, value: __il::ByRefMut<i32>) -> bool = "TryGetNumericValue";
            inst fn TryGetNumericValue_Token_ByRefMut1(token: crate::System::Net::Http::Headers::Token, value: __il::ByRefMut<i64>) -> bool = "TryGetNumericValue";
            inst fn TryGetTimeSpanValue(token: crate::System::Net::Http::Headers::Token) -> crate::System::Nullable_1<crate::System::TimeSpan>;
            inst fn _ctor(stream: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Position() -> i32;
            inst fn set_Position(value: i32);
        }
    }
}
