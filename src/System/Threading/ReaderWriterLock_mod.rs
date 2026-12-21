use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ReaderWriterLock")]
cordl_type! {
    #[il2cpp("System.Threading", "ReaderWriterLock", feature = "System+Threading+ReaderWriterLock")]
    class ReaderWriterLock: crate::System::Runtime::ConstrainedExecution::CriticalFinalizerObject {
        fields {
            pub seq_num: i32,
            pub state: i32,
            pub readers: i32,
            pub writer_lock_owner: i32,
            pub writer_queue: __il::Gc<crate::System::Threading::LockQueue>,
            pub reader_locks: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            inst fn AcquireReaderLock_i32_0(millisecondsTimeout: i32) = "AcquireReaderLock";
            inst fn AcquireReaderLock_i32_1(millisecondsTimeout: i32, initialLockCount: i32) = "AcquireReaderLock";
            inst fn AcquireWriterLock_i32_0(millisecondsTimeout: i32) = "AcquireWriterLock";
            inst fn AcquireWriterLock_i32_1(millisecondsTimeout: i32, initialLockCount: i32) = "AcquireWriterLock";
            virtual(1) fn Finalize();
            inst fn HasWriterLock() -> bool;
            ctor fn New();
            inst fn ReleaseReaderLock_0() = "ReleaseReaderLock";
            inst fn ReleaseReaderLock_i32_i32_1(currentCount: i32, releaseCount: i32) = "ReleaseReaderLock";
            inst fn ReleaseWriterLock_0() = "ReleaseWriterLock";
            inst fn ReleaseWriterLock_i32_1(releaseCount: i32) = "ReleaseWriterLock";
            inst fn _ctor() = ".ctor";
            inst fn get_IsWriterLockHeld() -> bool;
        }
    }
}
