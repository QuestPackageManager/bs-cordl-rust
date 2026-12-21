use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerNull")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerNull", feature = "Org+BouncyCastle+Asn1+BerNull")]
    class BerNull: crate::Org::BouncyCastle::Asn1::DerNull {
        methods {
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            ctor fn New_0();
            ctor fn New_i32_1(dummy: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(dummy: i32) = ".ctor";
        }
    }
}
