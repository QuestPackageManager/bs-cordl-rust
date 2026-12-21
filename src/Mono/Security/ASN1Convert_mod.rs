use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+ASN1Convert")]
cordl_type! {
    #[il2cpp("Mono.Security", "ASN1Convert", feature = "Mono+Security+ASN1Convert")]
    class ASN1Convert: __il::Il2CppObject {
        methods {
            static fn FromInt32(value: i32) -> __il::Gc<crate::Mono::Security::ASN1>;
            static fn FromOid(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Mono::Security::ASN1>;
            static fn FromUnsignedBigInteger(big: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Mono::Security::ASN1>;
            static fn ToDateTime(_cordl_time: __il::Gc<crate::Mono::Security::ASN1>) -> crate::System::DateTime;
            static fn ToInt32(asn1: __il::Gc<crate::Mono::Security::ASN1>) -> i32;
            static fn ToOid(asn1: __il::Gc<crate::Mono::Security::ASN1>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
