use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509ChainElementCollection"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509ChainElementCollection", feature = "System+Security+Cryptography+X509Certificates+X509ChainElementCollection")]
    class X509ChainElementCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::ArrayList>,
        }
        methods {
            inst fn Add(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>);
            inst fn Clear();
            inst fn Contains(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElementEnumerator>;
            ctor fn New();
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElement>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
