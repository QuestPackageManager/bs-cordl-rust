use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeParallelMultiHashMapIterator_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeParallelMultiHashMapIterator`1", feature = "Unity+Collections+NativeParallelMultiHashMapIterator_1")]
    struct NativeParallelMultiHashMapIterator_1<TKey> {
        fields {
            pub key: TKey,
            pub NextEntryIndex: i32,
            pub EntryIndex: i32,
        }
        methods {
            inst fn GetEntryIndex() -> i32;
        }
    }
}
