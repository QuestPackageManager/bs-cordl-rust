use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+ICipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "ICipher", feature = "Org+BouncyCastle+Crypto+ICipher")]
    interface ICipher, contract = ICipher_Methods {
        methods {
            virtual(0) fn GetMaxOutputSize(inputLen: i32) -> i32;
            virtual(1) fn GetUpdateOutputSize(inputLen: i32) -> i32;
            virtual(2) fn get_Stream() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
