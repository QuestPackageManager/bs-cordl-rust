use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IVerifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IVerifier", feature = "Org+BouncyCastle+Crypto+IVerifier")]
    interface IVerifier, contract = IVerifier_Methods {
        methods {
            virtual(0) fn IsVerified_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "IsVerified";
            virtual(1) fn IsVerified_i32_i32_1(source: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32) -> bool = "IsVerified";
        }
    }
}
