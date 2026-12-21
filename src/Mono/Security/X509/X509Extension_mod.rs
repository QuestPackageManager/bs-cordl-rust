use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X509Extension")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509Extension", feature = "Mono+Security+X509+X509Extension")]
    class X509Extension: __il::Il2CppObject {
        fields {
            pub extnOid: __il::Gc<__il::Il2CppString>,
            pub extnCritical: bool,
            pub extnValue: __il::Gc<crate::Mono::Security::ASN1>,
        }
        methods {
            virtual(4) fn Decode();
            virtual(5) fn Encode();
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_ASN1_0(asn1: __il::Gc<crate::Mono::Security::ASN1>);
            ctor fn New_X509Extension1(extension: __il::Gc<crate::Mono::Security::X509::X509Extension>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn WriteLine(sb: __il::Gc<crate::System::Text::StringBuilder>, n: i32, pos: i32);
            inst fn _ctor_ASN1_0(asn1: __il::Gc<crate::Mono::Security::ASN1>) = ".ctor";
            inst fn _ctor_X509Extension1(extension: __il::Gc<crate::Mono::Security::X509::X509Extension>) = ".ctor";
            inst fn get_Critical() -> bool;
            inst fn get_Oid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<crate::Mono::Security::ASN1>;
        }
    }
}
