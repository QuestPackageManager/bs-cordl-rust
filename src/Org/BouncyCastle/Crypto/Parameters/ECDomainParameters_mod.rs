use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ECDomainParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ECDomainParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ECDomainParameters")]
    class ECDomainParameters: __il::Il2CppObject {
        fields {
            pub curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>,
            pub seed: __il::Gc<__il::Il2CppArray<u8>>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
            pub n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub hInv: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            virtual(4) fn Equals_ECDomainParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetSeed() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_ECCurve_ECPoint_BigInteger1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_ECCurve_ECPoint_BigInteger_BigInteger2(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_ECCurve_ECPoint_BigInteger_BigInteger_Il2CppArray3(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seed: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_X9ECParameters0(x9: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>);
            inst fn ValidatePrivateScalar(d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ValidatePublicPoint_ECCurve_ECPoint1(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "ValidatePublicPoint";
            inst fn ValidatePublicPoint_ECPoint0(q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "ValidatePublicPoint";
            inst fn _ctor_ECCurve_ECPoint_BigInteger1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_ECCurve_ECPoint_BigInteger_BigInteger2(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_ECCurve_ECPoint_BigInteger_BigInteger_Il2CppArray3(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seed: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_X9ECParameters0(x9: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>) = ".ctor";
            inst fn get_Curve() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            inst fn get_H() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_HInv() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_N() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
