use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsDHVerifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsDHVerifier", feature = "Org+BouncyCastle+Crypto+Tls+TlsDHVerifier")]
    interface TlsDHVerifier, contract = TlsDHVerifier_Methods {
        methods {
            virtual(0) fn Accept(dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) -> bool;
        }
    }
}
