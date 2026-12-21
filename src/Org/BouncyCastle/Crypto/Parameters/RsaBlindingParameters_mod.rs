use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+RsaBlindingParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "RsaBlindingParameters", feature = "Org+BouncyCastle+Crypto+Parameters+RsaBlindingParameters")]
    class RsaBlindingParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>,
            pub blindingFactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            ctor fn New(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>, blindingFactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>, blindingFactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_BlindingFactor() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>;
        }
    }
}
