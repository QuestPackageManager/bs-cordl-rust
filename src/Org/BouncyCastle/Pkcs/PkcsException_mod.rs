use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+PkcsException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "PkcsException", feature = "Org+BouncyCastle+Pkcs+PkcsException")]
    class PkcsException: crate::System::Exception {
        methods {
            ctor fn New_Exception1(message: __il::Gc<__il::Il2CppString>, underlying: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString0(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Exception1(message: __il::Gc<__il::Il2CppString>, underlying: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
