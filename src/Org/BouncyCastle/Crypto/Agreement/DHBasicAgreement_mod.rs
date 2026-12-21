use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+DHBasicAgreement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement", "DHBasicAgreement", feature = "Org+BouncyCastle+Crypto+Agreement+DHBasicAgreement")]
    class DHBasicAgreement: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBasicAgreement,
        }
        fields {
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPrivateKeyParameters>,
            pub dhParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>,
        }
        methods {
            virtual(9) fn CalculateAgreement(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(8) fn GetFieldSize() -> i32;
            virtual(7) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
