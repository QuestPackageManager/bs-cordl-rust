use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsAgreementCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsAgreementCredentials", feature = "Org+BouncyCastle+Crypto+Tls+TlsAgreementCredentials")]
    interface TlsAgreementCredentials, contract = TlsAgreementCredentials_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials,
        }
        methods {
            virtual(0) fn GenerateAgreement(peerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
