use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+Drbg+ISP80090Drbg")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng.Drbg", "ISP80090Drbg", feature = "Org+BouncyCastle+Crypto+Prng+Drbg+ISP80090Drbg")]
    interface ISP80090Drbg, contract = ISP80090Drbg_Methods {
        methods {
            virtual(1) fn Generate(output: __il::Gc<__il::Il2CppArray<u8>>, additionalInput: __il::Gc<__il::Il2CppArray<u8>>, predictionResistant: bool) -> i32;
            virtual(2) fn Reseed(additionalInput: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(0) fn get_BlockSize() -> i32;
        }
    }
}
