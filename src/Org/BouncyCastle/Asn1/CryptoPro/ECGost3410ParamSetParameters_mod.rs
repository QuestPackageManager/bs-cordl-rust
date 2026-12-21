use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+CryptoPro+ECGost3410ParamSetParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.CryptoPro", "ECGost3410ParamSetParameters", feature = "Org+BouncyCastle+Asn1+CryptoPro+ECGost3410ParamSetParameters")]
    class ECGost3410ParamSetParameters: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub a: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub b: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub x: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub y: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::CryptoPro::ECGost3410ParamSetParameters> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::CryptoPro::ECGost3410ParamSetParameters> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_BigInteger_BigInteger_BigInteger_BigInteger_i32_BigInteger0(a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: i32, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger_BigInteger_BigInteger_i32_BigInteger0(a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: i32, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_A() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
