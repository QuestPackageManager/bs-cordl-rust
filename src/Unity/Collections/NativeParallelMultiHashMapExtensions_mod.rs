use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeParallelMultiHashMapExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeParallelMultiHashMapExtensions", feature = "Unity+Collections+NativeParallelMultiHashMapExtensions")]
    class NativeParallelMultiHashMapExtensions: __il::Il2CppObject {
        methods {
            static fn Initialize<TKey, TValue, U>(container: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<TKey, TValue>>, capacity: i32, allocator: __il::ByRefMut<U>);
        }
    }
}
