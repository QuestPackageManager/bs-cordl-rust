use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+CryptoPro+Gost3410ParamSetParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.CryptoPro", "Gost3410ParamSetParameters", feature = "Org+BouncyCastle+Asn1+CryptoPro+Gost3410ParamSetParameters")]
    class Gost3410ParamSetParameters: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub keySize: i32,
            pub p: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub a: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::CryptoPro::Gost3410ParamSetParameters> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::CryptoPro::Gost3410ParamSetParameters> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_i32_BigInteger_BigInteger_BigInteger0(keySize: i32, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_i32_BigInteger_BigInteger_BigInteger0(keySize: i32, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_A() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_KeySize() -> i32;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
