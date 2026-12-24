use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsDsaSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsDsaSigner", feature = "Org+BouncyCastle+Crypto+Tls+TlsDsaSigner")]
    class TlsDsaSigner: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsSigner, contract = TlsDsaSigner_Methods {
        methods {
            abstract(27) fn CreateDsaImpl(hashAlgorithm: u8) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDsa>;
            virtual(20) fn CreateSigner(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            virtual(22) fn CreateVerifyer(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            virtual(16) fn GenerateRawSignature(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, hash: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(24) fn MakeInitParameters(forSigning: bool, cp: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
            virtual(25) fn MakeSigner(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, raw: bool, forSigning: bool, cp: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            ctor fn New();
            virtual(18) fn VerifyRawSignature(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, sigBytes: __il::Gc<__il::Il2CppArray<u8>>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, hash: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor() = ".ctor";
            abstract(26) fn get_SignatureAlgorithm() -> u8;
        }
    }
}
