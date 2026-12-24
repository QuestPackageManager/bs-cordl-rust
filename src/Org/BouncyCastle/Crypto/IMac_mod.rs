use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IMac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IMac", feature = "Org+BouncyCastle+Crypto+IMac")]
    interface IMac, contract = IMac_Methods {
        methods {
            virtual(4) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(5) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(2) fn GetMacSize() -> i32;
            virtual(0) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(6) fn Reset();
            virtual(3) fn Update(input: u8);
            virtual(1) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
