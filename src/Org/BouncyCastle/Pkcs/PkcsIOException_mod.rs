use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+PkcsIOException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "PkcsIOException", feature = "Org+BouncyCastle+Pkcs+PkcsIOException")]
    class PkcsIOException: crate::System::IO::IOException {
        methods {
            ctor fn New_Exception1(message: __il::Gc<__il::Il2CppString>, underlying: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString0(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Exception1(message: __il::Gc<__il::Il2CppString>, underlying: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
