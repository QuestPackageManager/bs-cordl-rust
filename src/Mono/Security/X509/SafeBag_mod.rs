use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+SafeBag")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "SafeBag", feature = "Mono+Security+X509+SafeBag")]
    class SafeBag: __il::Il2CppObject {
        fields {
            pub _bagOID: __il::Gc<__il::Il2CppString>,
            pub _asn1: __il::Gc<crate::Mono::Security::ASN1>,
        }
        methods {
            ctor fn New(bagOID: __il::Gc<__il::Il2CppString>, asn1: __il::Gc<crate::Mono::Security::ASN1>);
            inst fn _ctor(bagOID: __il::Gc<__il::Il2CppString>, asn1: __il::Gc<crate::Mono::Security::ASN1>) = ".ctor";
            inst fn get_ASN1() -> __il::Gc<crate::Mono::Security::ASN1>;
            inst fn get_BagOID() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
