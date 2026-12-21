use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ElGamalKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ElGamalKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ElGamalKeyParameters")]
    class ElGamalKeyParameters: crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter {
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>,
        }
        methods {
            inst fn Equals_ElGamalKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(isPrivate: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>);
            inst fn _ctor(isPrivate: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>;
        }
    }
}
