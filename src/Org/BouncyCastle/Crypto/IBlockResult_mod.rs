use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IBlockResult")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IBlockResult", feature = "Org+BouncyCastle+Crypto+IBlockResult")]
    interface IBlockResult, contract = IBlockResult_Methods {
        methods {
            virtual(0) fn Collect_0() -> __il::Gc<__il::Il2CppArray<u8>> = "Collect";
            virtual(1) fn Collect_Il2CppArray_i32_1(destination: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "Collect";
        }
    }
}
