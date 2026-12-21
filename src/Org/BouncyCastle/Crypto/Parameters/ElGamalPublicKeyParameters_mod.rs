use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ElGamalPublicKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ElGamalPublicKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ElGamalPublicKeyParameters")]
    class ElGamalPublicKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::ElGamalKeyParameters {
        fields {
            pub y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            inst fn Equals_ElGamalPublicKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalPublicKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>);
            inst fn _ctor(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>) = ".ctor";
            inst fn get_Y() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
