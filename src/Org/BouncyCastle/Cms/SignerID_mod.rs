use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+SignerID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "SignerID", feature = "Org+BouncyCastle+Cms+SignerID")]
    class SignerID: crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector {
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
