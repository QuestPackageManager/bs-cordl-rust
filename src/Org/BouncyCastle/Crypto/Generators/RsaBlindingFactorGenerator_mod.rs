use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+RsaBlindingFactorGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "RsaBlindingFactorGenerator", feature = "Org+BouncyCastle+Crypto+Generators+RsaBlindingFactorGenerator")]
    class RsaBlindingFactorGenerator: __il::Il2CppObject {
        fields {
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            inst fn GenerateBlindingFactor() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Init(param: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
