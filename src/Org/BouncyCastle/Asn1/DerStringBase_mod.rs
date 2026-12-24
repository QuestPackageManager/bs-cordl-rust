use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerStringBase")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerStringBase", feature = "Org+BouncyCastle+Asn1+DerStringBase")]
    class DerStringBase: crate::Org::BouncyCastle::Asn1::Asn1Object, contract = DerStringBase_Methods {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1String,
        }
        methods {
            virtual(8) fn Asn1GetHashCode() -> i32;
            abstract(10) fn GetString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
