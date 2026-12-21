use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ExpiringDictionary_2")]
cordl_type! {
    #[il2cpp("", "ExpiringDictionary`2", feature = "ExpiringDictionary_2")]
    class ExpiringDictionary_2<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TValue>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        fields {
            pub _timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>,
            pub _expirationLengthMs: i64,
            pub _expirationQueue: __il::Gc<crate::GlobalNamespace::OrderedSet_1<__il::Gc<crate::GlobalNamespace::ExpiringDictionary_2_Entry<TKey, TValue>>>>,
            pub _entryLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, __il::Gc<crate::GlobalNamespace::ExpiringDictionary_2_Entry<TKey, TValue>>>>,
            pub _reusableEntries: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ExpiringDictionary_2_Entry<TKey, TValue>>>>,
        }
        consts {
            kMaxReusableEntries: i32 = 1024i32;
        }
        types {
            #[cfg(feature = "ExpiringDictionary_2+Entry")]
            pub Entry = crate::GlobalNamespace::ExpiringDictionary_2_Entry<TKey, TValue>;
        }
        methods {
            inst fn Add(key: TKey, value: TValue) -> bool;
            static fn CompareEntries(a: __il::Gc<crate::GlobalNamespace::ExpiringDictionary_2_Entry<TKey, TValue>>, b: __il::Gc<crate::GlobalNamespace::ExpiringDictionary_2_Entry<TKey, TValue>>) -> i32;
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn Dispose();
            inst fn Enumerate() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TValue>>;
            inst fn Get(key: TKey) -> TValue;
            inst fn GetEntry(key: TKey, value: TValue) -> __il::Gc<crate::GlobalNamespace::ExpiringDictionary_2_Entry<TKey, TValue>>;
            ctor fn New(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, expirationLengthMs: i64);
            inst fn PollUpdate();
            inst fn ReleaseEntry(entry: __il::Gc<crate::GlobalNamespace::ExpiringDictionary_2_Entry<TKey, TValue>>);
            inst fn Remove(key: TKey) -> bool;
            inst fn RemoveExpiredEntries();
            inst fn ResetExpiration(key: TKey);
            inst fn Set(key: TKey, value: TValue);
            inst fn System_Collections_Generic_IEnumerable_TValue__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TValue>> = "System.Collections.Generic.IEnumerable<TValue>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn TryGetValueAndResetExpiration(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, expirationLengthMs: i64) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(key: TKey) -> TValue;
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
#[cfg(feature = "cordl_class_ExpiringDictionary_2+Entry")]
cordl_type! {
    #[il2cpp("", "ExpiringDictionary`2/Entry", feature = "ExpiringDictionary_2+Entry")]
    class ExpiringDictionary_2_Entry<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub key: TKey,
            pub value: TValue,
            pub expireTime: i64,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
