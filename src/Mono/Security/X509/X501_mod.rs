use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X501")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X501", feature = "Mono+Security+X509+X501")]
    class X501: __il::Il2CppObject {
        methods {
            static fn AppendEntry(sb: __il::Gc<crate::System::Text::StringBuilder>, entry: __il::Gc<crate::Mono::Security::ASN1>, quotes: bool);
            static fn ToString_ASN1_0(seq: __il::Gc<crate::Mono::Security::ASN1>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString__cordl_bool_Il2CppString__cordl_bool1(seq: __il::Gc<crate::Mono::Security::ASN1>, reversed: bool, separator: __il::Gc<__il::Il2CppString>, quotes: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
        }
    }
}
