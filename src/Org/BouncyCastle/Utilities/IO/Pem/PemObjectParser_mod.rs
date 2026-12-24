use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+Pem+PemObjectParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO.Pem", "PemObjectParser", feature = "Org+BouncyCastle+Utilities+IO+Pem+PemObjectParser")]
    interface PemObjectParser, contract = PemObjectParser_Methods {
        methods {
            virtual(0) fn ParseObject(obj: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
