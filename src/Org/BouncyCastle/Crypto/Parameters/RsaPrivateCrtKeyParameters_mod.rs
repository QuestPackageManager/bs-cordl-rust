use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+RsaPrivateCrtKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "RsaPrivateCrtKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+RsaPrivateCrtKeyParameters")]
    class RsaPrivateCrtKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters {
        fields {
            pub e: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub dP: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub dQ: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub qInv: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger0(modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, privateExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, dP: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, dQ: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, qInv: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_RsaPrivateKeyStructure1(rsaPrivateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsaPrivateKeyStructure>);
            static fn ValidateValue(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, name: __il::Gc<__il::Il2CppString>, desc: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger_BigInteger0(modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, privateExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, dP: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, dQ: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, qInv: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_RsaPrivateKeyStructure1(rsaPrivateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsaPrivateKeyStructure>) = ".ctor";
            inst fn get_DP() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_DQ() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PublicExponent() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_QInv() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
