use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsSigner", feature = "Org+BouncyCastle+Crypto+Tls+TlsSigner")]
    interface TlsSigner, contract = TlsSigner_Methods {
        methods {
            virtual(5) fn CreateSigner_AsymmetricKeyParameter0(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "CreateSigner";
            virtual(6) fn CreateSigner_SignatureAndHashAlgorithm_AsymmetricKeyParameter1(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "CreateSigner";
            virtual(7) fn CreateVerifyer_AsymmetricKeyParameter0(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "CreateVerifyer";
            virtual(8) fn CreateVerifyer_SignatureAndHashAlgorithm_AsymmetricKeyParameter1(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "CreateVerifyer";
            virtual(1) fn GenerateRawSignature_AsymmetricKeyParameter_Il2CppArray0(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, md5AndSha1: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "GenerateRawSignature";
            virtual(2) fn GenerateRawSignature_SignatureAndHashAlgorithm_AsymmetricKeyParameter_Il2CppArray1(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, hash: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "GenerateRawSignature";
            virtual(0) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            virtual(9) fn IsValidPublicKey(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> bool;
            virtual(3) fn VerifyRawSignature_Il2CppArray_AsymmetricKeyParameter_Il2CppArray0(sigBytes: __il::Gc<__il::Il2CppArray<u8>>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, md5AndSha1: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "VerifyRawSignature";
            virtual(4) fn VerifyRawSignature_SignatureAndHashAlgorithm_Il2CppArray_AsymmetricKeyParameter_Il2CppArray1(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, sigBytes: __il::Gc<__il::Il2CppArray<u8>>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, hash: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "VerifyRawSignature";
        }
    }
}
