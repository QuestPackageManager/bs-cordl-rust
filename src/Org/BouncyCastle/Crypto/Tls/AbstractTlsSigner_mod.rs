use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsSigner", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsSigner")]
    class AbstractTlsSigner: __il::Il2CppObject, contract = AbstractTlsSigner_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsSigner,
        }
        fields {
            pub mContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
        }
        methods {
            virtual(19) fn CreateSigner_AsymmetricKeyParameter0(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "CreateSigner";
            abstract(20) fn CreateSigner_SignatureAndHashAlgorithm_AsymmetricKeyParameter1(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "CreateSigner";
            virtual(21) fn CreateVerifyer_AsymmetricKeyParameter0(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "CreateVerifyer";
            abstract(22) fn CreateVerifyer_SignatureAndHashAlgorithm_AsymmetricKeyParameter1(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "CreateVerifyer";
            virtual(15) fn GenerateRawSignature_AsymmetricKeyParameter_Il2CppArray0(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, md5AndSha1: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "GenerateRawSignature";
            abstract(16) fn GenerateRawSignature_SignatureAndHashAlgorithm_AsymmetricKeyParameter_Il2CppArray1(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, hash: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "GenerateRawSignature";
            virtual(14) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            abstract(23) fn IsValidPublicKey(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> bool;
            ctor fn New();
            virtual(17) fn VerifyRawSignature_Il2CppArray_AsymmetricKeyParameter_Il2CppArray0(sigBytes: __il::Gc<__il::Il2CppArray<u8>>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, md5AndSha1: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "VerifyRawSignature";
            abstract(18) fn VerifyRawSignature_SignatureAndHashAlgorithm_Il2CppArray_AsymmetricKeyParameter_Il2CppArray1(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, sigBytes: __il::Gc<__il::Il2CppArray<u8>>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, hash: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "VerifyRawSignature";
            inst fn _ctor() = ".ctor";
        }
    }
}
