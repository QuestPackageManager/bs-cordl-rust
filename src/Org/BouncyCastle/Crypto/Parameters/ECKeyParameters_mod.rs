use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ECKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ECKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ECKeyParameters")]
    class ECKeyParameters: crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter, contract = ECKeyParameters_Methods {
        fields {
            pub algorithm: __il::Gc<__il::Il2CppString>,
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>,
            pub publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            inst fn CreateKeyGenerationParameters(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECKeyGenerationParameters>;
            inst fn Equals_ECKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn LookupParameters(publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>;
            ctor fn New_DerObjectIdentifier1(algorithm: __il::Gc<__il::Il2CppString>, isPrivate: bool, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_ECDomainParameters0(algorithm: __il::Gc<__il::Il2CppString>, isPrivate: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>);
            static fn VerifyAlgorithmName(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_DerObjectIdentifier1(algorithm: __il::Gc<__il::Il2CppString>, isPrivate: bool, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_ECDomainParameters0(algorithm: __il::Gc<__il::Il2CppString>, isPrivate: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>;
            inst fn get_PublicKeyParamSet() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
