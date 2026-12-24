use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IXof")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IXof", feature = "Org+BouncyCastle+Crypto+IXof")]
    interface IXof, contract = IXof_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
        }
        methods {
            virtual(0) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, outLen: i32) -> i32;
            virtual(1) fn DoOutput(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, outLen: i32) -> i32;
        }
    }
}
