use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapBase_2")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMapBase`2", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapBase_2")]
    struct UnsafeParallelHashMapBase_2<TKey, TValue>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        consts {
            SentinelRefilling: i32 = -2i32;
            SentinelSwapInProgress: i32 = -3i32;
        }
        methods {
            static fn AddAtomicMulti(data: __il::Gc<__il::Il2CppObject>, key: TKey, item: TValue, threadIndex: i32);
            static fn AllocEntry(data: __il::Gc<__il::Il2CppObject>, threadIndex: i32) -> i32;
            static fn CheckIndexOutOfBounds(data: __il::Gc<__il::Il2CppObject>, idx: i32);
            static fn CheckOutOfCapacity(idx: i32, keyCapacity: i32);
            static fn Clear(data: __il::Gc<__il::Il2CppObject>);
            static fn FreeEntry(data: __il::Gc<__il::Il2CppObject>, idx: i32, threadIndex: i32);
            static fn RemoveKeyValue<TValueEQ>(data: __il::Gc<__il::Il2CppObject>, key: TKey, value: TValueEQ);
            static fn Remove_NativeParallelMultiHashMapIterator_1_1(data: __il::Gc<__il::Il2CppObject>, it: crate::Unity::Collections::NativeParallelMultiHashMapIterator_1<TKey>) = "Remove";
            static fn Remove_TKey__cordl_bool0(data: __il::Gc<__il::Il2CppObject>, key: TKey, isMultiHashMap: bool) -> i32 = "Remove";
            static fn SetValue(data: __il::Gc<__il::Il2CppObject>, it: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMapIterator_1<TKey>>, item: __il::ByRefMut<TValue>) -> bool;
            static fn ThrowFull();
            static fn ThrowInvalidIterator();
            static fn TryAdd(data: __il::Gc<__il::Il2CppObject>, key: TKey, item: TValue, isMultiHashMap: bool, allocation: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool;
            static fn TryAddAtomic(data: __il::Gc<__il::Il2CppObject>, key: TKey, item: TValue, threadIndex: i32) -> bool;
            static fn TryGetFirstValueAtomic(data: __il::Gc<__il::Il2CppObject>, key: TKey, item: __il::ByRefMut<TValue>, it: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMapIterator_1<TKey>>) -> bool;
            static fn TryGetNextValueAtomic(data: __il::Gc<__il::Il2CppObject>, item: __il::ByRefMut<TValue>, it: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMapIterator_1<TKey>>) -> bool;
        }
    }
}
