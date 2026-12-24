use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+BigIntegers")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities", "BigIntegers", feature = "Org+BouncyCastle+Utilities+BigIntegers")]
    class BigIntegers: __il::Il2CppObject, contract = BigIntegers_Methods {
        consts {
            MaxIterations: i32 = 1000i32;
        }
        methods {
            static fn AsUnsignedByteArray_BigInteger0(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>> = "AsUnsignedByteArray";
            static fn AsUnsignedByteArray_BigInteger_Il2CppArray_i32_i32_2(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "AsUnsignedByteArray";
            static fn AsUnsignedByteArray_i32_BigInteger1(length: i32, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>> = "AsUnsignedByteArray";
            static fn CreateRandomBigInteger(bitLength: i32, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CreateRandomInRange(min: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, max: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn GetUnsignedByteLength(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
