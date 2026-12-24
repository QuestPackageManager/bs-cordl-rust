use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+Pem+PemObjectGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO.Pem", "PemObjectGenerator", feature = "Org+BouncyCastle+Utilities+IO+Pem+PemObjectGenerator")]
    interface PemObjectGenerator, contract = PemObjectGenerator_Methods {
        methods {
            virtual(0) fn Generate() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>;
        }
    }
}
