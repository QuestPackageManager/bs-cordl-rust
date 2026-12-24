use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+ObjectModel+KeyedCollection_2")]
cordl_type! {
    #[il2cpp("System.Collections.ObjectModel", "KeyedCollection`2", feature = "System+Collections+ObjectModel+KeyedCollection_2")]
    class KeyedCollection_2<TKey, TItem>: crate::System::Collections::ObjectModel::Collection_1<TItem>, contract = KeyedCollection_2_Methods {
        fields {
            pub comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>,
            pub dict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TItem>>,
            pub keyCount: i32,
            pub threshold: i32,
        }
        methods {
            inst fn AddKey(key: TKey, item: TItem);
            virtual(35) fn ClearItems();
            inst fn Contains(key: TKey) -> bool;
            inst fn CreateDictionary();
            abstract(39) fn GetKeyForItem(item: TItem) -> TKey;
            virtual(36) fn InsertItem(index: i32, item: TItem);
            ctor fn New_0();
            ctor fn New_IEqualityComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            ctor fn New_IEqualityComparer_1_i32_2(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>, dictionaryCreationThreshold: i32);
            virtual(37) fn RemoveItem(index: i32);
            inst fn RemoveKey(key: TKey);
            virtual(38) fn SetItem(index: i32, item: TItem);
            inst fn TryGetValue(key: TKey, item: __il::ByRefMut<TItem>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEqualityComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn _ctor_IEqualityComparer_1_i32_2(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>, dictionaryCreationThreshold: i32) = ".ctor";
            inst fn get_Dictionary() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TItem>>;
            inst fn get_Item(key: TKey) -> TItem;
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::List_1<TItem>>;
        }
    }
}
