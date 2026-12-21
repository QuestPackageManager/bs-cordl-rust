use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+ArrayPoolEventSource")]
cordl_type! {
    #[il2cpp("System.Buffers", "ArrayPoolEventSource", feature = "System+Buffers+ArrayPoolEventSource")]
    class ArrayPoolEventSource: crate::System::Diagnostics::Tracing::EventSource {
        types {
            #[cfg(feature = "System+Buffers+ArrayPoolEventSource+BufferAllocatedReason")]
            pub BufferAllocatedReason = crate::System::Buffers::ArrayPoolEventSource_BufferAllocatedReason;
        }
        methods {
            inst fn BufferAllocated(bufferId: i32, bufferSize: i32, poolId: i32, bucketId: i32, reason: crate::System::Buffers::ArrayPoolEventSource_BufferAllocatedReason);
            inst fn BufferRented(bufferId: i32, bufferSize: i32, poolId: i32, bucketId: i32);
            inst fn BufferReturned(bufferId: i32, bufferSize: i32, poolId: i32);
            inst fn BufferTrimPoll(milliseconds: i32, pressure: i32);
            inst fn BufferTrimmed(bufferId: i32, bufferSize: i32, poolId: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Buffers+ArrayPoolEventSource+BufferAllocatedReason")]
cordl_type! {
    #[il2cpp("System.Buffers", "ArrayPoolEventSource/BufferAllocatedReason")]
    enum ArrayPoolEventSource_BufferAllocatedReason: i32 {
        OverMaximumSize = 1i32,
        PoolExhausted = 2i32,
        Pooled = 0i32,
    }
}
