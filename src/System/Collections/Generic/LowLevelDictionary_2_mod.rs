use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+LowLevelDictionary_2")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LowLevelDictionary`2", feature = "System+Collections+Generic+LowLevelDictionary_2")]
    class LowLevelDictionary_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub _buckets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::LowLevelDictionary_2_Entry<TKey, TValue>>>>,
            pub _numEntries: i32,
            pub _version: i32,
            pub _comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+LowLevelDictionary_2+DefaultComparer_1")]
            pub DefaultComparer_1<T> = crate::System::Collections::Generic::LowLevelDictionary_2_DefaultComparer_1<TKey, TValue, T>;
            #[cfg(feature = "System+Collections+Generic+LowLevelDictionary_2+Entry")]
            pub Entry = crate::System::Collections::Generic::LowLevelDictionary_2_Entry<TKey, TValue>;
        }
        methods {
            inst fn Clear(capacity: i32);
            inst fn ExpandBuckets();
            inst fn Find(key: TKey) -> __il::Gc<crate::System::Collections::Generic::LowLevelDictionary_2_Entry<TKey, TValue>>;
            inst fn GetBucket(key: TKey, numBuckets: i32) -> i32;
            ctor fn New_0();
            ctor fn New_i32_IEqualityComparer_1_1(capacity: i32, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            inst fn Remove(key: TKey) -> bool;
            inst fn UncheckedAdd(key: TKey, value: TValue) -> __il::Gc<crate::System::Collections::Generic::LowLevelDictionary_2_Entry<TKey, TValue>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_IEqualityComparer_1_1(capacity: i32, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+LowLevelDictionary_2+DefaultComparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LowLevelDictionary`2/DefaultComparer`1", feature = "System+Collections+Generic+LowLevelDictionary_2+DefaultComparer_1")]
    class LowLevelDictionary_2_DefaultComparer_1<TKey, TValue, T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<T>,
        }
        methods {
            inst fn Equals(x: T, y: T) -> bool;
            inst fn GetHashCode(obj: T) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+LowLevelDictionary_2+Entry")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LowLevelDictionary`2/Entry", feature = "System+Collections+Generic+LowLevelDictionary_2+Entry")]
    class LowLevelDictionary_2_Entry<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub _key: TKey,
            pub _value: TValue,
            pub _next: __il::Gc<crate::System::Collections::Generic::LowLevelDictionary_2_Entry<TKey, TValue>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
