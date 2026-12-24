use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IWrapper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IWrapper", feature = "Org+BouncyCastle+Crypto+IWrapper")]
    interface IWrapper, contract = IWrapper_Methods {
        methods {
            virtual(1) fn Init(forWrapping: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(3) fn Unwrap(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn Wrap(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(0) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
