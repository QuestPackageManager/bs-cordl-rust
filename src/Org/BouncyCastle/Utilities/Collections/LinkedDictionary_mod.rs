use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+LinkedDictionary")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "LinkedDictionary", feature = "Org+BouncyCastle+Utilities+Collections+LinkedDictionary")]
    class LinkedDictionary: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub hash: __il::Gc<crate::System::Collections::IDictionary>,
            pub keys: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            virtual(20) fn Add(k: __il::Gc<__il::Il2CppObject>, v: __il::Gc<__il::Il2CppObject>);
            virtual(21) fn Clear();
            virtual(22) fn Contains(k: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(23) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            virtual(25) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            ctor fn New();
            virtual(26) fn Remove(k: __il::Gc<__il::Il2CppObject>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            virtual(24) fn get_Count() -> i32;
            virtual(27) fn get_IsFixedSize() -> bool;
            virtual(28) fn get_IsReadOnly() -> bool;
            virtual(29) fn get_IsSynchronized() -> bool;
            virtual(33) fn get_Item(k: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(31) fn get_Keys() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(30) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(32) fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(34) fn set_Item(k: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
