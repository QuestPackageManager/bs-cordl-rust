use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DomainNameHelper")]
cordl_type! {
    #[il2cpp("System", "DomainNameHelper", feature = "System+DomainNameHelper")]
    class DomainNameHelper: __il::Il2CppObject {
        methods {
            static fn IdnEquivalent_Il2CppObject_i32_i32_ByRefMut_ByRefMut0(hostname: __il::Gc<__il::Il2CppObject>, start: i32, end: i32, allAscii: __il::ByRefMut<bool>, atLeastOneValidIdn: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppString> = "IdnEquivalent";
            static fn IdnEquivalent_Il2CppObject_i32_i32_ByRefMut_ByRefMut1(hostname: __il::Gc<__il::Il2CppObject>, start: i32, end: i32, allAscii: __il::ByRefMut<bool>, bidiStrippedHost: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppString> = "IdnEquivalent";
            static fn IsASCIILetterOrDigit(character: __il::Il2CppChar, notCanonical: __il::ByRefMut<bool>) -> bool;
            static fn IsIdnAce_Il2CppObject1(input: __il::Gc<__il::Il2CppObject>, index: i32) -> bool = "IsIdnAce";
            static fn IsIdnAce_Il2CppString0(input: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "IsIdnAce";
            static fn IsValid(name: __il::Gc<__il::Il2CppObject>, pos: u16, returnedEnd: __il::ByRefMut<i32>, notCanonical: __il::ByRefMut<bool>, notImplicitFile: bool) -> bool;
            static fn IsValidByIri(name: __il::Gc<__il::Il2CppObject>, pos: u16, returnedEnd: __il::ByRefMut<i32>, notCanonical: __il::ByRefMut<bool>, notImplicitFile: bool) -> bool;
            static fn IsValidDomainLabelCharacter(character: __il::Il2CppChar, notCanonical: __il::ByRefMut<bool>) -> bool;
            static fn ParseCanonicalName(str: __il::Gc<__il::Il2CppString>, start: i32, end: i32, loopback: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppString>;
            static fn UnicodeEquivalent_Il2CppObject_i32_ByRefMut_ByRefMut1(hostname: __il::Gc<__il::Il2CppObject>, start: i32, end: i32, allAscii: __il::ByRefMut<bool>, atLeastOneValidIdn: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppString> = "UnicodeEquivalent";
            static fn UnicodeEquivalent_Il2CppString_Il2CppObject_i32_0(idnHost: __il::Gc<__il::Il2CppString>, hostname: __il::Gc<__il::Il2CppObject>, start: i32, end: i32) -> __il::Gc<__il::Il2CppString> = "UnicodeEquivalent";
        }
    }
}
