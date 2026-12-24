use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1Null")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1Null", feature = "Org+BouncyCastle+Asn1+Asn1Null")]
    class Asn1Null: crate::Org::BouncyCastle::Asn1::Asn1Object, contract = Asn1Null_Methods {
        methods {
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
