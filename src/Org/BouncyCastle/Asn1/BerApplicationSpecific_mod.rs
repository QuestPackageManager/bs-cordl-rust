use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerApplicationSpecific")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerApplicationSpecific", feature = "Org+BouncyCastle+Asn1+BerApplicationSpecific")]
    class BerApplicationSpecific: crate::Org::BouncyCastle::Asn1::DerApplicationSpecific {
        methods {
            ctor fn New(tagNo: i32, vec: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            inst fn _ctor(tagNo: i32, vec: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
        }
    }
}
