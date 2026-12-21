use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerNull")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerNull", feature = "Org+BouncyCastle+Asn1+DerNull")]
    class DerNull: crate::Org::BouncyCastle::Asn1::Asn1Null {
        fields {
            pub zeroBytes: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            ctor fn New_0();
            ctor fn New_i32_1(dummy: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(dummy: i32) = ".ctor";
        }
    }
}
