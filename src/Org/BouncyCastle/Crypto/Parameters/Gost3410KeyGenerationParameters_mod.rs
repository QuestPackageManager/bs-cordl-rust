use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+Gost3410KeyGenerationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "Gost3410KeyGenerationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+Gost3410KeyGenerationParameters")]
    class Gost3410KeyGenerationParameters: crate::Org::BouncyCastle::Crypto::KeyGenerationParameters {
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>,
            pub publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            static fn LookupParameters(publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>;
            ctor fn New_DerObjectIdentifier1(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_Gost3410Parameters0(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>);
            inst fn _ctor_DerObjectIdentifier1(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_Gost3410Parameters0(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>;
            inst fn get_PublicKeyParamSet() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
