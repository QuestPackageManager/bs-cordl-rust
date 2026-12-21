use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AYellowpaper+SerializedCollections+DictionaryLookupTable_2")]
cordl_type! {
    #[il2cpp("AYellowpaper.SerializedCollections", "DictionaryLookupTable`2", feature = "AYellowpaper+SerializedCollections+DictionaryLookupTable_2")]
    class DictionaryLookupTable_2<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::AYellowpaper::SerializedCollections::IKeyable,
        }
        fields {
            pub _dictionary: __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<TKey, TValue>>,
            pub _occurences: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, __il::Gc<crate::System::Collections::Generic::List_1<i32>>>>,
        }
        methods {
            inst fn AddKey(key: __il::Gc<__il::Il2CppObject>);
            inst fn GetCount() -> i32;
            inst fn GetKeyAt(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetOccurences(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<i32>>;
            ctor fn New(dictionary: __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<TKey, TValue>>);
            inst fn RecalculateOccurences();
            inst fn RemoveAt(index: i32);
            inst fn RemoveDuplicates();
            inst fn RemoveKey(key: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(dictionary: __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
