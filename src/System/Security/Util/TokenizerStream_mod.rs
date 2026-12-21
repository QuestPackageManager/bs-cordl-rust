use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Util+TokenizerStream")]
cordl_type! {
    #[il2cpp("System.Security.Util", "TokenizerStream", feature = "System+Security+Util+TokenizerStream")]
    class TokenizerStream: __il::Il2CppObject {
        fields {
            pub m_countTokens: i32,
            pub m_headTokens: __il::Gc<crate::System::Security::Util::TokenizerShortBlock>,
            pub m_lastTokens: __il::Gc<crate::System::Security::Util::TokenizerShortBlock>,
            pub m_currentTokens: __il::Gc<crate::System::Security::Util::TokenizerShortBlock>,
            pub m_indexTokens: i32,
            pub m_headStrings: __il::Gc<crate::System::Security::Util::TokenizerStringBlock>,
            pub m_currentStrings: __il::Gc<crate::System::Security::Util::TokenizerStringBlock>,
            pub m_indexStrings: i32,
        }
        methods {
            inst fn AddString(str: __il::Gc<__il::Il2CppString>);
            inst fn AddToken(token: i16);
            inst fn GetNextFullToken() -> i16;
            inst fn GetNextString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetNextToken() -> i16;
            inst fn GetTokenCount() -> i32;
            inst fn GoToPosition(position: i32);
            ctor fn New();
            inst fn Reset();
            inst fn TagLastToken(tag: i16);
            inst fn ThrowAwayNextString();
            inst fn _ctor() = ".ctor";
        }
    }
}
