use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IDigest", feature = "Org+BouncyCastle+Crypto+IDigest")]
    interface IDigest, contract = IDigest_Methods {
        methods {
            virtual(4) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            virtual(5) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(2) fn GetByteLength() -> i32;
            virtual(1) fn GetDigestSize() -> i32;
            virtual(6) fn Reset();
            virtual(3) fn Update(input: u8);
            virtual(0) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
