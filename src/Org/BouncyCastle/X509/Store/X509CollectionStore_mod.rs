use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Store+X509CollectionStore")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Store", "X509CollectionStore", feature = "Org+BouncyCastle+X509+Store+X509CollectionStore")]
    class X509CollectionStore: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::X509::Store::IX509Store,
        }
        fields {
            pub _local: __il::Gc<crate::System::Collections::ICollection>,
        }
        methods {
            inst fn GetMatches(selector: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Selector>) -> __il::Gc<crate::System::Collections::ICollection>;
            ctor fn New(collection: __il::Gc<crate::System::Collections::ICollection>);
            inst fn _ctor(collection: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
        }
    }
}
