use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DefaultTlsAgreementCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DefaultTlsAgreementCredentials", feature = "Org+BouncyCastle+Crypto+Tls+DefaultTlsAgreementCredentials")]
    class DefaultTlsAgreementCredentials: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsAgreementCredentials {
        fields {
            pub mCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>,
            pub mPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub mBasicAgreement: __il::Gc<crate::Org::BouncyCastle::Crypto::IBasicAgreement>,
            pub mTruncateAgreement: bool,
        }
        methods {
            virtual(7) fn GenerateAgreement(peerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(certificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            inst fn _ctor(certificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            virtual(5) fn get_Certificate() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>;
        }
    }
}
