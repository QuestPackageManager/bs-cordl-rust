use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+MqvPublicParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "MqvPublicParameters", feature = "Org+BouncyCastle+Crypto+Parameters+MqvPublicParameters")]
    class MqvPublicParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub staticPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>,
            pub ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>,
        }
        methods {
            ctor fn New(staticPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>, ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>);
            inst fn _ctor(staticPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>, ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>) = ".ctor";
            virtual(5) fn get_EphemeralPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>;
            virtual(4) fn get_StaticPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>;
        }
    }
}
