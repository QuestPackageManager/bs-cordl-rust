use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+X9ECParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "X9ECParameters", feature = "Org+BouncyCastle+Asn1+X9+X9ECParameters")]
    class X9ECParameters: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub fieldID: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9FieldID>,
            pub curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECPoint>,
            pub n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub seed: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            inst fn GetSeed() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_ECCurve_ECPoint_BigInteger1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_ECCurve_ECPoint_BigInteger_BigInteger3(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_ECCurve_ECPoint_BigInteger_BigInteger_Il2CppArray4(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seed: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_ECCurve_X9ECPoint_BigInteger_BigInteger2(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_ECCurve_X9ECPoint_BigInteger_BigInteger_Il2CppArray5(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seed: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_ECCurve_ECPoint_BigInteger1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_ECCurve_ECPoint_BigInteger_BigInteger3(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_ECCurve_ECPoint_BigInteger_BigInteger_Il2CppArray4(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seed: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_ECCurve_X9ECPoint_BigInteger_BigInteger2(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_ECCurve_X9ECPoint_BigInteger_BigInteger_Il2CppArray5(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seed: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_BaseEntry() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECPoint>;
            inst fn get_Curve() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            inst fn get_CurveEntry() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9Curve>;
            inst fn get_FieldIDEntry() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9FieldID>;
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            inst fn get_H() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_N() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
