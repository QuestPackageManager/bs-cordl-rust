use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ECPrivateKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ECPrivateKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ECPrivateKeyParameters")]
    class ECPrivateKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::ECKeyParameters {
        fields {
            pub d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            inst fn Equals_ECPrivateKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_BigInteger_DerObjectIdentifier1(d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_BigInteger_ECDomainParameters0(d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>);
            ctor fn New_Il2CppString_BigInteger_DerObjectIdentifier3(algorithm: __il::Gc<__il::Il2CppString>, d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_Il2CppString_BigInteger_ECDomainParameters2(algorithm: __il::Gc<__il::Il2CppString>, d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>);
            inst fn _ctor_BigInteger_DerObjectIdentifier1(d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_BigInteger_ECDomainParameters0(d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>) = ".ctor";
            inst fn _ctor_Il2CppString_BigInteger_DerObjectIdentifier3(algorithm: __il::Gc<__il::Il2CppString>, d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_Il2CppString_BigInteger_ECDomainParameters2(algorithm: __il::Gc<__il::Il2CppString>, d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>) = ".ctor";
            inst fn get_D() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
