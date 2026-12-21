use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerTaggedObject")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerTaggedObject", feature = "Org+BouncyCastle+Asn1+DerTaggedObject")]
    class DerTaggedObject: crate::Org::BouncyCastle::Asn1::Asn1TaggedObject {
        methods {
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            ctor fn New__cordl_bool_i32_Asn1Encodable1(explicitly: bool, tagNo: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_i32_2(tagNo: i32);
            ctor fn New_i32_Asn1Encodable0(tagNo: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            inst fn _ctor__cordl_bool_i32_Asn1Encodable1(explicitly: bool, tagNo: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_i32_2(tagNo: i32) = ".ctor";
            inst fn _ctor_i32_Asn1Encodable0(tagNo: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
        }
    }
}
