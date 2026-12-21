use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DsaParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DsaParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DsaParameters")]
    class DsaParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub validation: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaValidationParameters>,
        }
        methods {
            inst fn Equals_DsaParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_BigInteger_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_DsaValidationParameters1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaValidationParameters>);
            inst fn _ctor_BigInteger_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_DsaValidationParameters1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaValidationParameters>) = ".ctor";
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_ValidationParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaValidationParameters>;
        }
    }
}
