use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IriHelper")]
cordl_type! {
    #[il2cpp("System", "IriHelper", feature = "System+IriHelper")]
    class IriHelper: __il::Il2CppObject {
        methods {
            static fn CheckIriUnicodeRange_Il2CppChar_ByRefMut__cordl_bool1(highSurr: __il::Il2CppChar, lowSurr: __il::Il2CppChar, surrogatePair: __il::ByRefMut<bool>, isQuery: bool) -> bool = "CheckIriUnicodeRange";
            static fn CheckIriUnicodeRange__cordl_bool0(unicode: __il::Il2CppChar, isQuery: bool) -> bool = "CheckIriUnicodeRange";
            static fn CheckIsReserved(ch: __il::Il2CppChar, component: crate::System::UriComponents) -> bool;
            static fn EscapeUnescapeIri(pInput: __il::Gc<__il::Il2CppObject>, start: i32, end: i32, component: crate::System::UriComponents) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
