use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DHParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DHParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DHParameters")]
    class DHParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub j: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m: i32,
            pub l: i32,
            pub validation: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHValidationParameters>,
        }
        consts {
            DefaultMinimumLength: i32 = 160i32;
        }
        methods {
            virtual(4) fn Equals_DHParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn GetDefaultMParam(lParam: i32) -> i32;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_BigInteger1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_BigInteger_BigInteger_DHValidationParameters4(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, j: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, validation: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHValidationParameters>);
            ctor fn New_BigInteger_i32_2(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, l: i32);
            ctor fn New_BigInteger_i32_i32_3(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, m: i32, l: i32);
            ctor fn New_BigInteger_i32_i32_BigInteger_DHValidationParameters5(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, m: i32, l: i32, j: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, validation: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHValidationParameters>);
            inst fn _ctor_BigInteger1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger_DHValidationParameters4(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, j: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, validation: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHValidationParameters>) = ".ctor";
            inst fn _ctor_BigInteger_i32_2(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, l: i32) = ".ctor";
            inst fn _ctor_BigInteger_i32_i32_3(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, m: i32, l: i32) = ".ctor";
            inst fn _ctor_BigInteger_i32_i32_BigInteger_DHValidationParameters5(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, m: i32, l: i32, j: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, validation: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHValidationParameters>) = ".ctor";
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_J() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_L() -> i32;
            inst fn get_M() -> i32;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_ValidationParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHValidationParameters>;
        }
    }
}
