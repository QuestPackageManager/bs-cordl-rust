use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpException", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpException")]
    class PgpException: crate::System::Exception {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn get_UnderlyingException() -> __il::Gc<crate::System::Exception>;
        }
    }
}
