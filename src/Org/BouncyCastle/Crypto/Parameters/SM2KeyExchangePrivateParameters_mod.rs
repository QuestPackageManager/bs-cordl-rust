use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+SM2KeyExchangePrivateParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "SM2KeyExchangePrivateParameters", feature = "Org+BouncyCastle+Crypto+Parameters+SM2KeyExchangePrivateParameters")]
    class SM2KeyExchangePrivateParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub mInitiator: bool,
            pub mStaticPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>,
            pub mStaticPublicPoint: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
            pub mEphemeralPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>,
            pub mEphemeralPublicPoint: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
        }
        methods {
            ctor fn New(initiator: bool, staticPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, ephemeralPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>);
            inst fn _ctor(initiator: bool, staticPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, ephemeralPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>) = ".ctor";
            virtual(7) fn get_EphemeralPrivateKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>;
            virtual(8) fn get_EphemeralPublicPoint() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(4) fn get_IsInitiator() -> bool;
            virtual(5) fn get_StaticPrivateKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>;
            virtual(6) fn get_StaticPublicPoint() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
        }
    }
}
