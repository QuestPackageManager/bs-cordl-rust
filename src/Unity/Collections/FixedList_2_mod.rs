use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedList_2")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedList`2", feature = "Unity+Collections+FixedList_2")]
    struct FixedList_2<T, U> {
        implements {
            crate::Unity::Collections::IIndexable_1<T>,
            crate::Unity::Collections::INativeList_1<T>,
        }
        fields {
            pub data: U,
        }
        methods {
            inst fn Add(item: __il::ByRef<T>);
            inst fn AddNoResize(item: __il::ByRef<T>);
            inst fn AddRange(ptr: __il::Gc<__il::Il2CppObject>, length: i32);
            inst fn AddRangeNoResize(ptr: __il::Gc<__il::Il2CppObject>, length: i32);
            inst fn AddReplicate(value: __il::ByRef<T>, count: i32);
            inst fn Clear();
            inst fn ElementAt(index: i32) -> T as __il::ByRefMut<T>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn Insert(index: i32, item: __il::ByRef<T>);
            inst fn InsertRange(index: i32, count: i32);
            inst fn InsertRangeWithBeginEnd(begin: i32, end: i32);
            inst fn RemoveAt(index: i32);
            inst fn RemoveAtSwapBack(index: i32);
            inst fn RemoveRange(index: i32, count: i32);
            inst fn RemoveRangeSwapBack(index: i32, count: i32);
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn ToNativeArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn get_Buffer() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Capacity() -> i32;
            inst fn get_Elements() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> T;
            inst fn get_Length() -> i32;
            inst fn get_LengthInBytes() -> i32;
            inst fn get_buffer() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_length() -> u16;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: T);
            inst fn set_Length(value: i32);
            inst fn set_length(value: u16);
        }
    }
}
