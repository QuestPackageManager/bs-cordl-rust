use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ConditionalWeakTable_2")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConditionalWeakTable`2", feature = "System+Runtime+CompilerServices+ConditionalWeakTable_2")]
    class ConditionalWeakTable_2<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub data: __il::Gc<__il::Il2CppArray<crate::System::Runtime::CompilerServices::Ephemeron>>,
            pub _lock: __il::Gc<__il::Il2CppObject>,
            pub _cordl_size: i32,
        }
        types {
            #[cfg(feature = "System+Runtime+CompilerServices+ConditionalWeakTable_2+CreateValueCallback")]
            pub CreateValueCallback = crate::System::Runtime::CompilerServices::ConditionalWeakTable_2_CreateValueCallback<TKey, TValue>;
            #[cfg(feature = "System+Runtime+CompilerServices+ConditionalWeakTable_2+Enumerator")]
            pub Enumerator = crate::System::Runtime::CompilerServices::ConditionalWeakTable_2_Enumerator<TKey, TValue>;
        }
        methods {
            inst fn Add(key: TKey, value: TValue);
            virtual(1) fn Finalize();
            inst fn GetValue(key: TKey, createValueCallback: __il::Gc<crate::System::Runtime::CompilerServices::ConditionalWeakTable_2_CreateValueCallback<TKey, TValue>>) -> TValue;
            ctor fn New();
            inst fn RecomputeSize();
            inst fn Rehash();
            inst fn RehashWithoutResize();
            inst fn Remove(key: TKey) -> bool;
            inst fn System_Collections_Generic_IEnumerable_System_Collections_Generic_KeyValuePair_TKey_TValue___GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>> = "System.Collections.Generic.IEnumerable<System.Collections.Generic.KeyValuePair<TKey,TValue>>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+CompilerServices+ConditionalWeakTable_2+CreateValueCallback"
)]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConditionalWeakTable`2/CreateValueCallback", feature = "System+Runtime+CompilerServices+ConditionalWeakTable_2+CreateValueCallback")]
    class ConditionalWeakTable_2_CreateValueCallback<TKey, TValue>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(key: TKey) -> TValue;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ConditionalWeakTable_2+Enumerator")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ConditionalWeakTable`2/Enumerator", feature = "System+Runtime+CompilerServices+ConditionalWeakTable_2+Enumerator")]
    class ConditionalWeakTable_2_Enumerator<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _table: __il::Gc<crate::System::Runtime::CompilerServices::ConditionalWeakTable_2<TKey, TValue>>,
            pub _currentIndex: i32,
            pub _current: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        }
        methods {
            inst fn Dispose();
            virtual(1) fn Finalize();
            inst fn MoveNext() -> bool;
            ctor fn New(table: __il::Gc<crate::System::Runtime::CompilerServices::ConditionalWeakTable_2<TKey, TValue>>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(table: __il::Gc<crate::System::Runtime::CompilerServices::ConditionalWeakTable_2<TKey, TValue>>) = ".ctor";
            inst fn get_Current() -> crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>;
        }
    }
}
