use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IMacDerivationFunction")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IMacDerivationFunction", feature = "Org+BouncyCastle+Crypto+IMacDerivationFunction")]
    interface IMacDerivationFunction, contract = IMacDerivationFunction_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationFunction,
        }
        methods {
            virtual(0) fn GetMac() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>;
        }
    }
}
