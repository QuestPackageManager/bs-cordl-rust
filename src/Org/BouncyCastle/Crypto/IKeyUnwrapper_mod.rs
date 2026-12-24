use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IKeyUnwrapper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IKeyUnwrapper", feature = "Org+BouncyCastle+Crypto+IKeyUnwrapper")]
    interface IKeyUnwrapper, contract = IKeyUnwrapper_Methods {
        methods {
            virtual(1) fn Unwrap(cipherText: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockResult>;
            virtual(0) fn get_AlgorithmDetails() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
