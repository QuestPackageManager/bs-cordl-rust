use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Store+X509StoreFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Store", "X509StoreFactory", feature = "Org+BouncyCastle+X509+Store+X509StoreFactory")]
    class X509StoreFactory: __il::Il2CppObject {
        methods {
            static fn Create(_cordl_type: __il::Gc<__il::Il2CppString>, parameters: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509StoreParameters>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn checkCorrectType(coll: __il::Gc<crate::System::Collections::ICollection>, t: __il::Gc<crate::System::Type>);
        }
    }
}
