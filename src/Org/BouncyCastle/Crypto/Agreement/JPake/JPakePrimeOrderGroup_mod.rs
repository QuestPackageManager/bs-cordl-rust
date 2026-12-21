use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+JPake+JPakePrimeOrderGroup")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.JPake", "JPakePrimeOrderGroup", feature = "Org+BouncyCastle+Crypto+Agreement+JPake+JPakePrimeOrderGroup")]
    class JPakePrimeOrderGroup: __il::Il2CppObject {
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            ctor fn New_BigInteger_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New__cordl_bool1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, skipChecks: bool);
            inst fn _ctor_BigInteger_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor__cordl_bool1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, skipChecks: bool) = ".ctor";
            virtual(6) fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(4) fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(5) fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
