use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+ECDHCBasicAgreement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement", "ECDHCBasicAgreement", feature = "Org+BouncyCastle+Crypto+Agreement+ECDHCBasicAgreement")]
    class ECDHCBasicAgreement: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBasicAgreement,
        }
        fields {
            pub privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>,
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
