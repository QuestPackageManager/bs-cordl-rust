use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+NaccacheSternKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "NaccacheSternKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+NaccacheSternKeyParameters")]
    class NaccacheSternKeyParameters: crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter {
        fields {
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub lowerSigmaBound: i32,
        }
        methods {
            ctor fn New(privateKey: bool, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lowerSigmaBound: i32);
            inst fn _ctor(privateKey: bool, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lowerSigmaBound: i32) = ".ctor";
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_LowerSigmaBound() -> i32;
            inst fn get_Modulus() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
