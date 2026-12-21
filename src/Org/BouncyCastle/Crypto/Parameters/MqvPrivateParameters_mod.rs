use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+MqvPrivateParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "MqvPrivateParameters", feature = "Org+BouncyCastle+Crypto+Parameters+MqvPrivateParameters")]
    class MqvPrivateParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub staticPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>,
            pub ephemeralPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>,
            pub ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>,
        }
        methods {
            ctor fn New_ECPrivateKeyParameters_ECPrivateKeyParameters0(staticPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, ephemeralPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>);
            ctor fn New_ECPublicKeyParameters1(staticPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, ephemeralPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>);
            inst fn _ctor_ECPrivateKeyParameters_ECPrivateKeyParameters0(staticPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, ephemeralPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>) = ".ctor";
            inst fn _ctor_ECPublicKeyParameters1(staticPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, ephemeralPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>) = ".ctor";
            virtual(5) fn get_EphemeralPrivateKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>;
            virtual(6) fn get_EphemeralPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>;
            virtual(4) fn get_StaticPrivateKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>;
        }
    }
}
