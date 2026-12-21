use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ElGamalPrivateKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ElGamalPrivateKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ElGamalPrivateKeyParameters")]
    class ElGamalPrivateKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::ElGamalKeyParameters {
        fields {
            pub x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            inst fn Equals_ElGamalPrivateKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalPrivateKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>);
            inst fn _ctor(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>) = ".ctor";
            inst fn get_X() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
