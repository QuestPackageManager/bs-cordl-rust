use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+DHParameter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "DHParameter", feature = "Org+BouncyCastle+Asn1+Pkcs+DHParameter")]
    class DHParameter: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub l: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_BigInteger_BigInteger_i32_0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, l: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger_i32_0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, l: i32) = ".ctor";
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_L() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
