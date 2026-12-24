use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+IDictionary")]
cordl_type! {
    #[il2cpp("System.Collections", "IDictionary", feature = "System+Collections+IDictionary")]
    interface IDictionary, contract = IDictionary_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(5) fn Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(6) fn Clear();
            virtual(4) fn Contains(key: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(9) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            virtual(10) fn Remove(key: __il::Gc<__il::Il2CppObject>);
            virtual(8) fn get_IsFixedSize() -> bool;
            virtual(7) fn get_IsReadOnly() -> bool;
            virtual(0) fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(2) fn get_Keys() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(3) fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(1) fn set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
