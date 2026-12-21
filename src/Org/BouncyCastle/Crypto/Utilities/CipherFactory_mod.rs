use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Utilities+CipherFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Utilities", "CipherFactory", feature = "Org+BouncyCastle+Crypto+Utilities+CipherFactory")]
    class CipherFactory: __il::Il2CppObject {
        methods {
            static fn CreateCipher(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::BufferedBlockCipher>;
            static fn CreateContentCipher(forEncryption: bool, encKey: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, encryptionAlgID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
