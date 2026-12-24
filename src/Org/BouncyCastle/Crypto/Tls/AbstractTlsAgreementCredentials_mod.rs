use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsAgreementCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsAgreementCredentials", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsAgreementCredentials")]
    class AbstractTlsAgreementCredentials: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsCredentials, contract = AbstractTlsAgreementCredentials_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsAgreementCredentials,
            crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials,
        }
        methods {
            abstract(7) fn GenerateAgreement(peerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
