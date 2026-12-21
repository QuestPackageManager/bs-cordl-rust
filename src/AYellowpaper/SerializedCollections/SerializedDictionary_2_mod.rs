use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AYellowpaper+SerializedCollections+SerializedDictionary_2")]
cordl_type! {
    #[il2cpp("AYellowpaper.SerializedCollections", "SerializedDictionary`2", feature = "AYellowpaper+SerializedCollections+SerializedDictionary_2")]
    class SerializedDictionary_2<TKey, TValue>: crate::System::Collections::Generic::Dictionary_2<TKey, TValue> {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub _serializedList: __il::Gc<crate::System::Collections::Generic::List_1<crate::AYellowpaper::SerializedCollections::SerializedKeyValuePair_2<TKey, TValue>>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_IDictionary_2_2(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>);
            ctor fn New_IDictionary_2_IEqualityComparer_1_3(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            ctor fn New_IEnumerable_1_4(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>);
            ctor fn New_IEnumerable_1_IEqualityComparer_1_5(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            ctor fn New_IEqualityComparer_1_6(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            ctor fn New_SerializedDictionary_2_1(serializedDictionary: __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<TKey, TValue>>);
            ctor fn New_i32_7(capacity: i32);
            ctor fn New_i32_IEqualityComparer_1_8(capacity: i32, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn SyncDictionaryToBackingField_Editor();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDictionary_2_2(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn _ctor_IDictionary_2_IEqualityComparer_1_3(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_4(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_IEqualityComparer_1_5(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn _ctor_IEqualityComparer_1_6(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn _ctor_SerializedDictionary_2_1(serializedDictionary: __il::Gc<crate::AYellowpaper::SerializedCollections::SerializedDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn _ctor_i32_7(capacity: i32) = ".ctor";
            inst fn _ctor_i32_IEqualityComparer_1_8(capacity: i32, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
        }
    }
}
