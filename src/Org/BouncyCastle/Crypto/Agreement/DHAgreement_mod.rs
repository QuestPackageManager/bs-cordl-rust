use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+DHAgreement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement", "DHAgreement", feature = "Org+BouncyCastle+Crypto+Agreement+DHAgreement")]
    class DHAgreement: __il::Il2CppObject {
        fields {
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPrivateKeyParameters>,
            pub dhParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>,
            pub privateValue: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            inst fn CalculateAgreement(_cordl_pub: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPublicKeyParameters>, message: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn CalculateMessage() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
