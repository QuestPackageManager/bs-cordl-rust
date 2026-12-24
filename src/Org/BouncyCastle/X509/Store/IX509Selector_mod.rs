use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Store+IX509Selector")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Store", "IX509Selector", feature = "Org+BouncyCastle+X509+Store+IX509Selector")]
    interface IX509Selector, contract = IX509Selector_Methods {
        implements {
            crate::System::ICloneable,
        }
        methods {
            virtual(0) fn Match(obj: __il::Gc<__il::Il2CppObject>) -> bool;
        }
    }
}
