use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Store+IX509Store")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Store", "IX509Store", feature = "Org+BouncyCastle+X509+Store+IX509Store")]
    interface IX509Store, contract = IX509Store_Methods {
        methods {
            virtual(0) fn GetMatches(selector: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Selector>) -> __il::Gc<crate::System::Collections::ICollection>;
        }
    }
}
