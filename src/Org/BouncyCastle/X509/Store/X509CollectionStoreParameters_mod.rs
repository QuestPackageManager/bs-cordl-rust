use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Store+X509CollectionStoreParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Store", "X509CollectionStoreParameters", feature = "Org+BouncyCastle+X509+Store+X509CollectionStoreParameters")]
    class X509CollectionStoreParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::X509::Store::IX509StoreParameters,
        }
        fields {
            pub collection: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn GetCollection() -> __il::Gc<crate::System::Collections::ICollection>;
            ctor fn New(collection: __il::Gc<crate::System::Collections::ICollection>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(collection: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
        }
    }
}
