use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+ECMqvBasicAgreement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement", "ECMqvBasicAgreement", feature = "Org+BouncyCastle+Crypto+Agreement+ECMqvBasicAgreement")]
    class ECMqvBasicAgreement: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBasicAgreement,
        }
        fields {
            pub privParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::MqvPrivateParameters>,
        }
        methods {
            virtual(9) fn CalculateAgreement(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateMqvAgreement(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>, d1U: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, d2U: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, Q2U: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>, Q1V: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>, Q2V: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(8) fn GetFieldSize() -> i32;
            virtual(7) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
