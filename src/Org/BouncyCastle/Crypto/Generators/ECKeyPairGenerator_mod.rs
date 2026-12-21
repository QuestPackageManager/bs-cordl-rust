use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+ECKeyPairGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "ECKeyPairGenerator", feature = "Org+BouncyCastle+Crypto+Generators+ECKeyPairGenerator")]
    class ECKeyPairGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricCipherKeyPairGenerator,
        }
        fields {
            pub algorithm: __il::Gc<__il::Il2CppString>,
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>,
            pub publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            virtual(6) fn CreateBasePointMultiplier() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>;
            static fn FindECCurveByOid(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            inst fn GenerateKeyPair() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            static fn GetCorrespondingPublicKey(privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
            ctor fn New_0();
            ctor fn New_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
