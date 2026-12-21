use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+EnvelopedDataHelper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "EnvelopedDataHelper", feature = "Org+BouncyCastle+Cms+EnvelopedDataHelper")]
    class EnvelopedDataHelper: __il::Il2CppObject {
        methods {
            static fn CreateContentCipher(forEncryption: bool, encKey: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, encryptionAlgID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateKeyGenerator(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::CipherKeyGenerator>;
            inst fn GenerateEncryptionAlgID(encryptionOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
