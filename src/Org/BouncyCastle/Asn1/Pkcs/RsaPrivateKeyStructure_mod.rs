use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+RsaPrivateKeyStructure")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "RsaPrivateKeyStructure", feature = "Org+BouncyCastle+Asn1+Pkcs+RsaPrivateKeyStructure")]
    class RsaPrivateKeyStructure: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub privateExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub prime1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub prime2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub exponent1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub exponent2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub coefficient: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsaPrivateKeyStructure> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsaPrivateKeyStructure> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger0(modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, privateExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, prime1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, prime2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, exponent1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, exponent2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, coefficient: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger0(modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, privateExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, prime1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, prime2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, exponent1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, exponent2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, coefficient: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_Coefficient() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Exponent1() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Exponent2() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Modulus() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Prime1() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Prime2() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PrivateExponent() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PublicExponent() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
