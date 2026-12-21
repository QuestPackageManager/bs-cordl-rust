use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ElGamalParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ElGamalParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ElGamalParameters")]
    class ElGamalParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub l: i32,
        }
        methods {
            inst fn Equals_ElGamalParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_i32_1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, l: i32);
            inst fn _ctor_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_i32_1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, l: i32) = ".ctor";
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_L() -> i32;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
