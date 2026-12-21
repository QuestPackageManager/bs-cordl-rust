use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Store+NoSuchStoreException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Store", "NoSuchStoreException", feature = "Org+BouncyCastle+X509+Store+NoSuchStoreException")]
    class NoSuchStoreException: crate::Org::BouncyCastle::X509::Store::X509StoreException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>) = ".ctor";
        }
    }
}
