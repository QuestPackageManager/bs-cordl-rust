use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Mime+MailBnfHelper")]
cordl_type! {
    #[il2cpp("System.Net.Mime", "MailBnfHelper", feature = "System+Net+Mime+MailBnfHelper")]
    class MailBnfHelper: __il::Il2CppObject {
        methods {
            static fn CreateCharactersAllowedInAtoms() -> __il::Gc<__il::Il2CppArray<bool>>;
            static fn CreateCharactersAllowedInComments() -> __il::Gc<__il::Il2CppArray<bool>>;
            static fn CreateCharactersAllowedInDomainLiterals() -> __il::Gc<__il::Il2CppArray<bool>>;
            static fn CreateCharactersAllowedInHeaderNames() -> __il::Gc<__il::Il2CppArray<bool>>;
            static fn CreateCharactersAllowedInQuotedStrings() -> __il::Gc<__il::Il2CppArray<bool>>;
            static fn CreateCharactersAllowedInTokens() -> __il::Gc<__il::Il2CppArray<bool>>;
            static fn IsAllowedWhiteSpace(c: __il::Il2CppChar) -> bool;
        }
    }
}
