use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+Gost3410Parameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "Gost3410Parameters", feature = "Org+BouncyCastle+Crypto+Parameters+Gost3410Parameters")]
    class Gost3410Parameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub validation: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410ValidationParameters>,
        }
        methods {
            inst fn Equals_Gost3410Parameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_BigInteger_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_Gost3410ValidationParameters1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, validation: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410ValidationParameters>);
            inst fn _ctor_BigInteger_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_Gost3410ValidationParameters1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, validation: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410ValidationParameters>) = ".ctor";
            inst fn get_A() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_ValidationParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410ValidationParameters>;
        }
    }
}
