use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+Utilities")]
cordl_type! {
    #[il2cpp("System.Buffers", "Utilities", feature = "System+Buffers+Utilities")]
    class Utilities: __il::Il2CppObject {
        methods {
            static fn GetMaxSizeForBucket(binIndex: i32) -> i32;
            static fn SelectBucketIndex(bufferSize: i32) -> i32;
        }
    }
}
