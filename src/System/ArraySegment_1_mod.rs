use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ArraySegment_1")]
cordl_type! {
    #[il2cpp("System", "ArraySegment`1", feature = "System+ArraySegment_1")]
    struct ArraySegment_1<T> {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IList_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::Generic::IReadOnlyList_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _array: __il::Gc<__il::Il2CppArray<T>>,
            pub _offset: i32,
            pub _count: i32,
        }
        types {
            #[cfg(feature = "System+ArraySegment_1+Enumerator")]
            pub Enumerator = crate::System::ArraySegment_1_Enumerator<T>;
        }
        methods {
            inst fn CopyTo(destination: __il::Gc<__il::Il2CppArray<T>>, destinationIndex: i32);
            inst fn Equals_ArraySegment_1_1(obj: crate::System::ArraySegment_1<T>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn GetEnumerator() -> crate::System::ArraySegment_1_Enumerator<T>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn System_Collections_Generic_ICollection_T__Add(item: T) = "System.Collections.Generic.ICollection<T>.Add";
            inst fn System_Collections_Generic_ICollection_T__Clear() = "System.Collections.Generic.ICollection<T>.Clear";
            inst fn System_Collections_Generic_ICollection_T__Contains(item: T) -> bool = "System.Collections.Generic.ICollection<T>.Contains";
            inst fn System_Collections_Generic_ICollection_T__Remove(item: T) -> bool = "System.Collections.Generic.ICollection<T>.Remove";
            inst fn System_Collections_Generic_ICollection_T__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<T>.get_IsReadOnly";
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_Generic_IList_T__IndexOf(item: T) -> i32 = "System.Collections.Generic.IList<T>.IndexOf";
            inst fn System_Collections_Generic_IList_T__Insert(index: i32, item: T) = "System.Collections.Generic.IList<T>.Insert";
            inst fn System_Collections_Generic_IList_T__RemoveAt(index: i32) = "System.Collections.Generic.IList<T>.RemoveAt";
            inst fn System_Collections_Generic_IList_T__get_Item(index: i32) -> T = "System.Collections.Generic.IList<T>.get_Item";
            inst fn System_Collections_Generic_IList_T__set_Item(index: i32, value: T) = "System.Collections.Generic.IList<T>.set_Item";
            inst fn System_Collections_Generic_IReadOnlyList_T__get_Item(index: i32) -> T = "System.Collections.Generic.IReadOnlyList<T>.get_Item";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ThrowInvalidOperationIfDefault();
            inst fn _ctor_Il2CppArray0(array: __il::Gc<__il::Il2CppArray<T>>) = ".ctor";
            inst fn _ctor_i32_i32_1(array: __il::Gc<__il::Il2CppArray<T>>, offset: i32, count: i32) = ".ctor";
            inst fn get_Array() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn get_Count() -> i32;
            static fn get_Empty() -> crate::System::ArraySegment_1<T>;
            inst fn get_Offset() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+ArraySegment_1+Enumerator")]
cordl_type! {
    #[il2cpp("System", "ArraySegment`1/Enumerator", feature = "System+ArraySegment_1+Enumerator")]
    struct ArraySegment_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _array: __il::Gc<__il::Il2CppArray<T>>,
            pub _start: i32,
            pub _end: i32,
            pub _current: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(arraySegment: crate::System::ArraySegment_1<T>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
