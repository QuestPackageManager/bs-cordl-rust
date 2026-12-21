use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+NaccacheSternPrivateKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "NaccacheSternPrivateKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+NaccacheSternPrivateKeyParameters")]
    class NaccacheSternPrivateKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::NaccacheSternKeyParameters {
        fields {
            pub phiN: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub smallPrimes: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            ctor fn New_ArrayList0(g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lowerSigmaBound: i32, smallPrimes: __il::Gc<crate::System::Collections::ArrayList>, phiN: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_IList1(g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lowerSigmaBound: i32, smallPrimes: __il::Gc<crate::System::Collections::IList>, phiN: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor_ArrayList0(g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lowerSigmaBound: i32, smallPrimes: __il::Gc<crate::System::Collections::ArrayList>, phiN: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_IList1(g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lowerSigmaBound: i32, smallPrimes: __il::Gc<crate::System::Collections::IList>, phiN: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_PhiN() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_SmallPrimes() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_SmallPrimesList() -> __il::Gc<crate::System::Collections::IList>;
        }
    }
}
