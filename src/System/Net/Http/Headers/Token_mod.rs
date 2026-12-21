use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Token")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Token", feature = "System+Net+Http+Headers+Token")]
    struct Token {
        fields {
            pub _cordl_type: crate::System::Net::Http::Headers::Token_Type,
            pub _StartPosition_k__BackingField: i32,
            pub _EndPosition_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "System+Net+Http+Headers+Token+Type")]
            pub Type = crate::System::Net::Http::Headers::Token_Type;
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(_cordl_type: crate::System::Net::Http::Headers::Token_Type, startPosition: i32, endPosition: i32) = ".ctor";
            inst fn get_EndPosition() -> i32;
            inst fn get_Kind() -> crate::System::Net::Http::Headers::Token_Type;
            inst fn get_StartPosition() -> i32;
            static fn op_Implicit(token: crate::System::Net::Http::Headers::Token) -> crate::System::Net::Http::Headers::Token_Type;
            inst fn set_EndPosition(value: i32);
            inst fn set_StartPosition(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Token+Type")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Token/Type")]
    enum Token_Type: i32 {
        End = 1i32,
        Error = 0i32,
        OpenParens = 9i32,
        QuotedString = 3i32,
        SeparatorComma = 8i32,
        SeparatorDash = 7i32,
        SeparatorEqual = 4i32,
        SeparatorSemicolon = 5i32,
        SeparatorSlash = 6i32,
        Token = 2i32,
    }
}
