use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+SM2KeyExchangePublicParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "SM2KeyExchangePublicParameters", feature = "Org+BouncyCastle+Crypto+Parameters+SM2KeyExchangePublicParameters")]
    class SM2KeyExchangePublicParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub mStaticPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>,
            pub mEphemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>,
        }
        methods {
            ctor fn New(staticPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>, ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>);
            inst fn _ctor(staticPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>, ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>) = ".ctor";
            virtual(5) fn get_EphemeralPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>;
            virtual(4) fn get_StaticPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>;
        }
    }
}
