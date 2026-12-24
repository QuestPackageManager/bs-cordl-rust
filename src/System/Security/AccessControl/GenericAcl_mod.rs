use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+GenericAcl")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "GenericAcl", feature = "System+Security+AccessControl+GenericAcl")]
    class GenericAcl: __il::Il2CppObject, contract = GenericAcl_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        methods {
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Security::AccessControl::GenericAce>>>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Security::AccessControl::AceEnumerator>;
            ctor fn New();
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            abstract(9) fn get_Count() -> i32;
            inst fn get_IsSynchronized() -> bool;
            abstract(10) fn get_Item(index: i32) -> __il::Gc<crate::System::Security::AccessControl::GenericAce>;
            virtual(12) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            abstract(11) fn set_Item(index: i32, value: __il::Gc<crate::System::Security::AccessControl::GenericAce>);
        }
    }
}
