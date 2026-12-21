use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+Pkcs12StoreBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "Pkcs12StoreBuilder", feature = "Org+BouncyCastle+Pkcs+Pkcs12StoreBuilder")]
    class Pkcs12StoreBuilder: __il::Il2CppObject {
        fields {
            pub keyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub certAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub keyPrfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub certPrfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub useDerEncoding: bool,
        }
        methods {
            inst fn Build() -> __il::Gc<crate::Org::BouncyCastle::Pkcs::Pkcs12Store>;
            ctor fn New();
            inst fn SetCertAlgorithm(certAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Pkcs::Pkcs12StoreBuilder>;
            inst fn SetKeyAlgorithm_DerObjectIdentifier0(keyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Pkcs::Pkcs12StoreBuilder> = "SetKeyAlgorithm";
            inst fn SetKeyAlgorithm_DerObjectIdentifier1(keyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keyPrfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Pkcs::Pkcs12StoreBuilder> = "SetKeyAlgorithm";
            inst fn SetUseDerEncoding(useDerEncoding: bool) -> __il::Gc<crate::Org::BouncyCastle::Pkcs::Pkcs12StoreBuilder>;
            inst fn _ctor() = ".ctor";
        }
    }
}
