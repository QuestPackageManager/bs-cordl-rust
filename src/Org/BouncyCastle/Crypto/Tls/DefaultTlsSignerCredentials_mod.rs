use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DefaultTlsSignerCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DefaultTlsSignerCredentials", feature = "Org+BouncyCastle+Crypto+Tls+DefaultTlsSignerCredentials")]
    class DefaultTlsSignerCredentials: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsSignerCredentials {
        fields {
            pub mContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
            pub mCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>,
            pub mPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub mSignatureAndHashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>,
            pub mSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSigner>,
        }
        methods {
            virtual(8) fn GenerateCertificateSignature(hash: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_SignatureAndHashAlgorithm1(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, certificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, signatureAndHashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>);
            ctor fn New_TlsContext_Certificate_AsymmetricKeyParameter0(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, certificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            inst fn _ctor_SignatureAndHashAlgorithm1(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, certificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, signatureAndHashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>) = ".ctor";
            inst fn _ctor_TlsContext_Certificate_AsymmetricKeyParameter0(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, certificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            virtual(5) fn get_Certificate() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>;
            virtual(9) fn get_SignatureAndHashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>;
        }
    }
}
