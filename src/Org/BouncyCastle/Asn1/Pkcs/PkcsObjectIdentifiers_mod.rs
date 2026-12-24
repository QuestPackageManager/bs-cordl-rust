use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+PkcsObjectIdentifiers")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "PkcsObjectIdentifiers", feature = "Org+BouncyCastle+Asn1+Pkcs+PkcsObjectIdentifiers")]
    class PkcsObjectIdentifiers: __il::Il2CppObject, contract = PkcsObjectIdentifiers_Methods {
        consts {
            BagTypes: &'static str = "1.2.840.113549.1.12.10.1";
            CertTypes: &'static str = "1.2.840.113549.1.9.22";
            CrlTypes: &'static str = "1.2.840.113549.1.9.23";
            DigestAlgorithm: &'static str = "1.2.840.113549.2";
            EncryptionAlgorithm: &'static str = "1.2.840.113549.3";
            IdAA: &'static str = "1.2.840.113549.1.9.16.2";
            IdCT: &'static str = "1.2.840.113549.1.9.16.1";
            IdCti: &'static str = "1.2.840.113549.1.9.16.6";
            IdSpq: &'static str = "1.2.840.113549.1.9.16.5";
            Pkcs1: &'static str = "1.2.840.113549.1.1";
            Pkcs12: &'static str = "1.2.840.113549.1.12";
            Pkcs12PbeIds: &'static str = "1.2.840.113549.1.12.1";
            Pkcs3: &'static str = "1.2.840.113549.1.3";
            Pkcs5: &'static str = "1.2.840.113549.1.5";
            Pkcs7: &'static str = "1.2.840.113549.1.7";
            Pkcs9: &'static str = "1.2.840.113549.1.9";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
