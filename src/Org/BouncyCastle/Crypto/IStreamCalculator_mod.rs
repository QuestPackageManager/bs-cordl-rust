use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IStreamCalculator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IStreamCalculator", feature = "Org+BouncyCastle+Crypto+IStreamCalculator")]
    interface IStreamCalculator, contract = IStreamCalculator_Methods {
        methods {
            virtual(1) fn GetResult() -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn get_Stream() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
