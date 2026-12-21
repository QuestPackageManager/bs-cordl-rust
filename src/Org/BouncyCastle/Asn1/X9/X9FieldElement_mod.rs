use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+X9FieldElement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "X9FieldElement", feature = "Org+BouncyCastle+Asn1+X9+X9FieldElement")]
    class X9FieldElement: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub f: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>,
        }
        methods {
            ctor fn New_BigInteger_Asn1OctetString1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_ECFieldElement0(f: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>);
            ctor fn New_i32_i32_i32_i32_Asn1OctetString2(m: i32, k1: i32, k2: i32, k3: i32, s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_BigInteger_Asn1OctetString1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_ECFieldElement0(f: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_Asn1OctetString2(m: i32, k1: i32, k2: i32, k3: i32, s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
        }
    }
}
