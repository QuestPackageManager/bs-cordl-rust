use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Utilities+AlgorithmIdentifierFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Utilities", "AlgorithmIdentifierFactory", feature = "Org+BouncyCastle+Crypto+Utilities+AlgorithmIdentifierFactory")]
    class AlgorithmIdentifierFactory: __il::Il2CppObject {
        methods {
            static fn GenerateEncryptionAlgID(encryptionOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keySize: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
