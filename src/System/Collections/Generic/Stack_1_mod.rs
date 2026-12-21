use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+Stack_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "Stack`1", feature = "System+Collections+Generic+Stack_1")]
    class Stack_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _array: __il::Gc<__il::Il2CppArray<T>>,
            pub _size: i32,
            pub _version: i32,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+Stack_1+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::Stack_1_Enumerator<T>;
        }
        methods {
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn GetEnumerator() -> crate::System::Collections::Generic::Stack_1_Enumerator<T>;
            ctor fn New_0();
            ctor fn New_i32_1(capacity: i32);
            inst fn Peek() -> T;
            inst fn Pop() -> T;
            inst fn Push(item: T);
            inst fn PushWithResize(item: T);
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ThrowForEmptyStack();
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn TryPop(result: __il::ByRefMut<T>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+Stack_1+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "Stack`1/Enumerator", feature = "System+Collections+Generic+Stack_1+Enumerator")]
    struct Stack_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _stack: __il::Gc<crate::System::Collections::Generic::Stack_1<T>>,
            pub _version: i32,
            pub _index: i32,
            pub _currentElement: T,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn ThrowEnumerationNotStartedOrEnded();
            inst fn _ctor(stack: __il::Gc<crate::System::Collections::Generic::Stack_1<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
