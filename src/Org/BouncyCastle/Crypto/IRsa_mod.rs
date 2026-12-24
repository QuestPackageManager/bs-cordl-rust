use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IRsa")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IRsa", feature = "Org+BouncyCastle+Crypto+IRsa")]
    interface IRsa, contract = IRsa_Methods {
        methods {
            virtual(3) fn ConvertInput(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(5) fn ConvertOutput(result: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(1) fn GetInputBlockSize() -> i32;
            virtual(2) fn GetOutputBlockSize() -> i32;
            virtual(0) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(4) fn ProcessBlock(input: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
