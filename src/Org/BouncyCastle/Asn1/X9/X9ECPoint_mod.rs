use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+X9ECPoint")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "X9ECPoint", feature = "Org+BouncyCastle+Asn1+X9+X9ECPoint")]
    class X9ECPoint: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub encoding: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>,
            pub p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
        }
        methods {
            inst fn GetPointEncoding() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_ECCurve_Asn1OctetString3(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_ECCurve_Il2CppArray2(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, encoding: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_ECPoint0(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>);
            ctor fn New_ECPoint__cordl_bool1(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, compressed: bool);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_ECCurve_Asn1OctetString3(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_ECCurve_Il2CppArray2(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, encoding: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_ECPoint0(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) = ".ctor";
            inst fn _ctor_ECPoint__cordl_bool1(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, compressed: bool) = ".ctor";
            inst fn get_IsPointCompressed() -> bool;
            inst fn get_Point() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
        }
    }
}
