use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+RecipientID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "RecipientID", feature = "Org+BouncyCastle+Cms+RecipientID")]
    class RecipientID: crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector {
        fields {
            pub keyIdentifier: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_KeyIdentifier() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn set_KeyIdentifier(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
