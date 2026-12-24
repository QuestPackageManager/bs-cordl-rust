use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+ICipherBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "ICipherBuilder", feature = "Org+BouncyCastle+Crypto+ICipherBuilder")]
    interface ICipherBuilder, contract = ICipherBuilder_Methods {
        methods {
            virtual(2) fn BuildCipher(stream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipher>;
            virtual(1) fn GetMaxOutputSize(inputLen: i32) -> i32;
            virtual(0) fn get_AlgorithmDetails() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
