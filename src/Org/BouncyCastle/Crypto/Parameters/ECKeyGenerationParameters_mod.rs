use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ECKeyGenerationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ECKeyGenerationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ECKeyGenerationParameters")]
    class ECKeyGenerationParameters: crate::Org::BouncyCastle::Crypto::KeyGenerationParameters {
        fields {
            pub domainParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>,
            pub publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            ctor fn New_DerObjectIdentifier1(publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_ECDomainParameters0(domainParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_DerObjectIdentifier1(publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_ECDomainParameters0(domainParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn get_DomainParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>;
            inst fn get_PublicKeyParamSet() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
