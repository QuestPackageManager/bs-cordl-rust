use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedList4096Bytes_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedList4096Bytes`1", feature = "Unity+Collections+FixedList4096Bytes_1")]
    struct FixedList4096Bytes_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::IComparable_1<crate::Unity::Collections::FixedList128Bytes_1<T>>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedList32Bytes_1<T>>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedList4096Bytes_1<T>>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedList512Bytes_1<T>>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedList64Bytes_1<T>>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedList128Bytes_1<T>>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedList32Bytes_1<T>>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedList4096Bytes_1<T>>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedList512Bytes_1<T>>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedList64Bytes_1<T>>,
            crate::Unity::Collections::IIndexable_1<T>,
            crate::Unity::Collections::INativeList_1<T>,
        }
        fields {
            pub data: crate::Unity::Collections::FixedBytes4096Align8,
        }
        types {
            #[cfg(feature = "Unity+Collections+FixedList4096Bytes_1+Enumerator")]
            pub Enumerator = crate::Unity::Collections::FixedList4096Bytes_1_Enumerator<T>;
        }
        methods {
            inst fn Add(item: __il::ByRef<T>);
            inst fn AddNoResize(item: __il::ByRef<T>);
            inst fn AddRange(ptr: __il::Gc<__il::Il2CppObject>, length: i32);
            inst fn AddRangeNoResize(ptr: __il::Gc<__il::Il2CppObject>, length: i32);
            inst fn AddReplicate(value: __il::ByRef<T>, count: i32);
            inst fn Clear();
            inst fn CompareTo_FixedList128Bytes_1_2(other: crate::Unity::Collections::FixedList128Bytes_1<T>) -> i32 = "CompareTo";
            inst fn CompareTo_FixedList32Bytes_1_0(other: crate::Unity::Collections::FixedList32Bytes_1<T>) -> i32 = "CompareTo";
            inst fn CompareTo_FixedList4096Bytes_1_4(other: crate::Unity::Collections::FixedList4096Bytes_1<T>) -> i32 = "CompareTo";
            inst fn CompareTo_FixedList512Bytes_1_3(other: crate::Unity::Collections::FixedList512Bytes_1<T>) -> i32 = "CompareTo";
            inst fn CompareTo_FixedList64Bytes_1_1(other: crate::Unity::Collections::FixedList64Bytes_1<T>) -> i32 = "CompareTo";
            inst fn ElementAt(index: i32) -> T as __il::ByRefMut<T>;
            inst fn Equals_FixedList128Bytes_1_2(other: crate::Unity::Collections::FixedList128Bytes_1<T>) -> bool = "Equals";
            inst fn Equals_FixedList32Bytes_1_0(other: crate::Unity::Collections::FixedList32Bytes_1<T>) -> bool = "Equals";
            inst fn Equals_FixedList4096Bytes_1_4(other: crate::Unity::Collections::FixedList4096Bytes_1<T>) -> bool = "Equals";
            inst fn Equals_FixedList512Bytes_1_3(other: crate::Unity::Collections::FixedList512Bytes_1<T>) -> bool = "Equals";
            inst fn Equals_FixedList64Bytes_1_1(other: crate::Unity::Collections::FixedList64Bytes_1<T>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject5(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn GetEnumerator() -> crate::Unity::Collections::FixedList4096Bytes_1_Enumerator<T>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn Initialize_ByRef0(other: __il::ByRef<crate::Unity::Collections::FixedList32Bytes_1<T>>) -> i32 = "Initialize";
            inst fn Initialize_ByRef1(other: __il::ByRef<crate::Unity::Collections::FixedList64Bytes_1<T>>) -> i32 = "Initialize";
            inst fn Initialize_ByRef2(other: __il::ByRef<crate::Unity::Collections::FixedList128Bytes_1<T>>) -> i32 = "Initialize";
            inst fn Initialize_ByRef3(other: __il::ByRef<crate::Unity::Collections::FixedList512Bytes_1<T>>) -> i32 = "Initialize";
            inst fn Insert(index: i32, item: __il::ByRef<T>);
            inst fn InsertRange(index: i32, count: i32);
            inst fn InsertRangeWithBeginEnd(begin: i32, end: i32);
            inst fn RemoveAt(index: i32);
            inst fn RemoveAtSwapBack(index: i32);
            inst fn RemoveRange(index: i32, count: i32);
            inst fn RemoveRangeSwapBack(index: i32, count: i32);
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn ToNativeArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn _ctor_ByRef0(other: __il::ByRef<crate::Unity::Collections::FixedList32Bytes_1<T>>) = ".ctor";
            inst fn _ctor_ByRef1(other: __il::ByRef<crate::Unity::Collections::FixedList64Bytes_1<T>>) = ".ctor";
            inst fn _ctor_ByRef2(other: __il::ByRef<crate::Unity::Collections::FixedList128Bytes_1<T>>) = ".ctor";
            inst fn _ctor_ByRef3(other: __il::ByRef<crate::Unity::Collections::FixedList512Bytes_1<T>>) = ".ctor";
            inst fn get_Buffer() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Capacity() -> i32;
            inst fn get_Elements() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> T;
            inst fn get_Length() -> i32;
            inst fn get_LengthInBytes() -> i32;
            inst fn get_buffer() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_length() -> u16;
            static fn op_Equality_ByRef_ByRef0(a: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>, b: __il::ByRef<crate::Unity::Collections::FixedList32Bytes_1<T>>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef1(a: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>, b: __il::ByRef<crate::Unity::Collections::FixedList64Bytes_1<T>>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef2(a: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>, b: __il::ByRef<crate::Unity::Collections::FixedList128Bytes_1<T>>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef3(a: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>, b: __il::ByRef<crate::Unity::Collections::FixedList512Bytes_1<T>>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef4(a: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>, b: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>) -> bool = "op_Equality";
            static fn op_Implicit_ByRef0(other: __il::ByRef<crate::Unity::Collections::FixedList32Bytes_1<T>>) -> crate::Unity::Collections::FixedList4096Bytes_1<T> = "op_Implicit";
            static fn op_Implicit_ByRef1(other: __il::ByRef<crate::Unity::Collections::FixedList64Bytes_1<T>>) -> crate::Unity::Collections::FixedList4096Bytes_1<T> = "op_Implicit";
            static fn op_Implicit_ByRef2(other: __il::ByRef<crate::Unity::Collections::FixedList128Bytes_1<T>>) -> crate::Unity::Collections::FixedList4096Bytes_1<T> = "op_Implicit";
            static fn op_Implicit_ByRef3(other: __il::ByRef<crate::Unity::Collections::FixedList512Bytes_1<T>>) -> crate::Unity::Collections::FixedList4096Bytes_1<T> = "op_Implicit";
            static fn op_Inequality_ByRef_ByRef0(a: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>, b: __il::ByRef<crate::Unity::Collections::FixedList32Bytes_1<T>>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef1(a: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>, b: __il::ByRef<crate::Unity::Collections::FixedList64Bytes_1<T>>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef2(a: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>, b: __il::ByRef<crate::Unity::Collections::FixedList128Bytes_1<T>>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef3(a: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>, b: __il::ByRef<crate::Unity::Collections::FixedList512Bytes_1<T>>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef4(a: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>, b: __il::ByRef<crate::Unity::Collections::FixedList4096Bytes_1<T>>) -> bool = "op_Inequality";
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: T);
            inst fn set_Length(value: i32);
            inst fn set_length(value: u16);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+FixedList4096Bytes_1+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedList4096Bytes`1/Enumerator", feature = "Unity+Collections+FixedList4096Bytes_1+Enumerator")]
    struct FixedList4096Bytes_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_List: crate::Unity::Collections::FixedList4096Bytes_1<T>,
            pub m_Index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(list: __il::ByRefMut<crate::Unity::Collections::FixedList4096Bytes_1<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
