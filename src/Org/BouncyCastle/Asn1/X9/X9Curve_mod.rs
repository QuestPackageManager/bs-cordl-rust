use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+X9Curve")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "X9Curve", feature = "Org+BouncyCastle+Asn1+X9+X9Curve")]
    class X9Curve: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>,
            pub seed: __il::Gc<__il::Il2CppArray<u8>>,
            pub fieldIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            inst fn GetSeed() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_ECCurve0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>);
            ctor fn New_ECCurve_Il2CppArray1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, seed: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_X9FieldID_Asn1Sequence2(fieldID: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9FieldID>, seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_X9FieldID_BigInteger_BigInteger_Asn1Sequence3(fieldID: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9FieldID>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_ECCurve0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>) = ".ctor";
            inst fn _ctor_ECCurve_Il2CppArray1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, seed: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_X9FieldID_Asn1Sequence2(fieldID: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9FieldID>, seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_X9FieldID_BigInteger_BigInteger_Asn1Sequence3(fieldID: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9FieldID>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_Curve() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
        }
    }
}
