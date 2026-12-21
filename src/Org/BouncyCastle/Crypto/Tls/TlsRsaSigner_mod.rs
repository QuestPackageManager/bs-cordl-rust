use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsRsaSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsRsaSigner", feature = "Org+BouncyCastle+Crypto+Tls+TlsRsaSigner")]
    class TlsRsaSigner: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsSigner {
        methods {
            virtual(25) fn CreateRsaImpl() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>;
            virtual(20) fn CreateSigner(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            virtual(22) fn CreateVerifyer(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            virtual(16) fn GenerateRawSignature(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, hash: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(23) fn IsValidPublicKey(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> bool;
            virtual(24) fn MakeSigner(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, raw: bool, forSigning: bool, cp: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            ctor fn New();
            virtual(18) fn VerifyRawSignature(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, sigBytes: __il::Gc<__il::Il2CppArray<u8>>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, hash: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
