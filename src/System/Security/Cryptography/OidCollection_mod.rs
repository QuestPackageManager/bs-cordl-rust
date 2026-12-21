use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+OidCollection")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "OidCollection", feature = "System+Security+Cryptography+OidCollection")]
    class OidCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Security::Cryptography::Oid>>>,
        }
        methods {
            inst fn Add(oid: __il::Gc<crate::System::Security::Cryptography::Oid>) -> i32;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Security::Cryptography::OidEnumerator>;
            ctor fn New();
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Security::Cryptography::Oid>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
