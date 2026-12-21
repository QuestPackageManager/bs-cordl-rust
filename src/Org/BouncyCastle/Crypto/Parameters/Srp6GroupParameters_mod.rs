use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+Srp6GroupParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "Srp6GroupParameters", feature = "Org+BouncyCastle+Crypto+Parameters+Srp6GroupParameters")]
    class Srp6GroupParameters: __il::Il2CppObject {
        fields {
            pub n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            ctor fn New(N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor(N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_N() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
