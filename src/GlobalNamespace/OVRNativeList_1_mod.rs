use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRNativeList_1")]
cordl_type! {
    #[il2cpp("", "OVRNativeList`1", feature = "OVRNativeList_1")]
    struct OVRNativeList_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::Generic::IReadOnlyList_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        fields {
            pub _array: crate::Unity::Collections::NativeArray_1<T>,
            pub _allocator: crate::Unity::Collections::Allocator,
            pub _Count_k__BackingField: i32,
        }
        methods {
            inst fn Add(item: T);
            inst fn AddRange(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn AsNativeArray() -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn AsReadOnlySpan() -> crate::System::ReadOnlySpan_1<T>;
            inst fn AsSpan() -> crate::System::Span_1<T>;
            inst fn Clear();
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(dependency: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn EnsureCapacity(capacity: i32);
            inst fn GetEnumerator() -> crate::Unity::Collections::NativeArray_1_Enumerator<T>;
            inst fn PtrToElementAt(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_Allocator1(allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_Nullable_1_Allocator0(initialCapacity: crate::System::Nullable_1<i32>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_Data() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_IsCreated() -> bool;
            inst fn get_Item(index: i32) -> T;
            static fn op_Implicit_OVRNativeList_1_0(list: crate::GlobalNamespace::OVRNativeList_1<T>) -> __il::Gc<__il::Il2CppObject> = "op_Implicit";
            static fn op_Implicit_OVRNativeList_1_1(list: crate::GlobalNamespace::OVRNativeList_1<T>) -> crate::System::Span_1<T> = "op_Implicit";
            static fn op_Implicit_OVRNativeList_1_2(list: crate::GlobalNamespace::OVRNativeList_1<T>) -> crate::System::ReadOnlySpan_1<T> = "op_Implicit";
            inst fn set_Count(value: i32);
            inst fn set_Item(index: i32, value: T);
        }
    }
}
