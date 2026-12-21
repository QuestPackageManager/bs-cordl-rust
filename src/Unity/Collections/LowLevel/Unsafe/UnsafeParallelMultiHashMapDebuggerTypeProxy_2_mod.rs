use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelMultiHashMapDebuggerTypeProxy_2"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelMultiHashMapDebuggerTypeProxy`2", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelMultiHashMapDebuggerTypeProxy_2")]
    class UnsafeParallelMultiHashMapDebuggerTypeProxy_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub m_Target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelMultiHashMap_2<TKey, TValue>,
        }
        methods {
            static fn GetUniqueKeyArray(hashMap: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelMultiHashMap_2<TKey, TValue>>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::System::ValueTuple_2<crate::Unity::Collections::NativeArray_1<TKey>, i32>;
            ctor fn New(target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelMultiHashMap_2<TKey, TValue>);
            inst fn _ctor(target: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelMultiHashMap_2<TKey, TValue>) = ".ctor";
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::ListPair_2<TKey, __il::Gc<crate::System::Collections::Generic::List_1<TValue>>>>>;
        }
    }
}
