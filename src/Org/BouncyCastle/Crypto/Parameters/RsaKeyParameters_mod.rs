use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+RsaKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "RsaKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+RsaKeyParameters")]
    class RsaKeyParameters: crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter {
        fields {
            pub modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub exponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(isPrivate: bool, modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, exponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            static fn Validate(modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor(isPrivate: bool, modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, exponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_Exponent() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Modulus() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
