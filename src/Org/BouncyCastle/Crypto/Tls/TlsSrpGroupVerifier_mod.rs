use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsSrpGroupVerifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsSrpGroupVerifier", feature = "Org+BouncyCastle+Crypto+Tls+TlsSrpGroupVerifier")]
    interface TlsSrpGroupVerifier, contract = TlsSrpGroupVerifier_Methods {
        methods {
            virtual(0) fn Accept(group: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>) -> bool;
        }
    }
}
