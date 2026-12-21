use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ReaderWriterLockSlim")]
cordl_type! {
    #[il2cpp("System.Threading", "ReaderWriterLockSlim", feature = "System+Threading+ReaderWriterLockSlim")]
    class ReaderWriterLockSlim: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub fIsReentrant: bool,
            pub myLock: i32,
            pub numWriteWaiters: u32,
            pub numReadWaiters: u32,
            pub numWriteUpgradeWaiters: u32,
            pub numUpgradeWaiters: u32,
            pub fNoWaiters: bool,
            pub upgradeLockOwnerId: i32,
            pub writeLockOwnerId: i32,
            pub writeEvent: __il::Gc<crate::System::Threading::EventWaitHandle>,
            pub readEvent: __il::Gc<crate::System::Threading::EventWaitHandle>,
            pub upgradeEvent: __il::Gc<crate::System::Threading::EventWaitHandle>,
            pub waitUpgradeEvent: __il::Gc<crate::System::Threading::EventWaitHandle>,
            pub lockID: i64,
            pub fUpgradeThreadHoldingRead: bool,
            pub owners: u32,
            pub fDisposed: bool,
        }
        types {
            #[cfg(feature = "System+Threading+ReaderWriterLockSlim+TimeoutTracker")]
            pub TimeoutTracker = crate::System::Threading::ReaderWriterLockSlim_TimeoutTracker;
        }
        methods {
            inst fn ClearUpgraderWaiting();
            inst fn ClearWriterAcquired();
            inst fn ClearWritersWaiting();
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EnterMyLock();
            inst fn EnterMyLockSpin();
            inst fn EnterReadLock();
            inst fn EnterUpgradeableReadLock();
            inst fn EnterWriteLock();
            inst fn ExitAndWakeUpAppropriateReadWaiters();
            inst fn ExitAndWakeUpAppropriateWaiters();
            inst fn ExitAndWakeUpAppropriateWaitersPreferringWriters();
            inst fn ExitMyLock();
            inst fn ExitReadLock();
            inst fn ExitUpgradeableReadLock();
            inst fn ExitWriteLock();
            inst fn GetNumReaders() -> u32;
            inst fn GetThreadRWCount(dontAllocate: bool) -> __il::Gc<crate::System::Threading::ReaderWriterCount>;
            inst fn InitializeThreadCounts();
            static fn IsRWEntryEmpty(rwc: __il::Gc<crate::System::Threading::ReaderWriterCount>) -> bool;
            inst fn IsRwHashEntryChanged(lrwc: __il::Gc<crate::System::Threading::ReaderWriterCount>) -> bool;
            inst fn IsWriterAcquired() -> bool;
            inst fn LazyCreateEvent(waitEvent: __il::ByRefMut<__il::Gc<crate::System::Threading::EventWaitHandle>>, makeAutoResetEvent: bool);
            ctor fn New_0();
            ctor fn New_LockRecursionPolicy1(recursionPolicy: crate::System::Threading::LockRecursionPolicy);
            inst fn SetUpgraderWaiting();
            inst fn SetWriterAcquired();
            inst fn SetWritersWaiting();
            static fn SpinWait(SpinCount: i32);
            inst fn TryEnterReadLockCore(timeout: crate::System::Threading::ReaderWriterLockSlim_TimeoutTracker) -> bool;
            inst fn TryEnterReadLock_ReaderWriterLockSlim_TimeoutTracker1(timeout: crate::System::Threading::ReaderWriterLockSlim_TimeoutTracker) -> bool = "TryEnterReadLock";
            inst fn TryEnterReadLock_i32_0(millisecondsTimeout: i32) -> bool = "TryEnterReadLock";
            inst fn TryEnterUpgradeableReadLockCore(timeout: crate::System::Threading::ReaderWriterLockSlim_TimeoutTracker) -> bool;
            inst fn TryEnterUpgradeableReadLock_ReaderWriterLockSlim_TimeoutTracker1(timeout: crate::System::Threading::ReaderWriterLockSlim_TimeoutTracker) -> bool = "TryEnterUpgradeableReadLock";
            inst fn TryEnterUpgradeableReadLock_i32_0(millisecondsTimeout: i32) -> bool = "TryEnterUpgradeableReadLock";
            inst fn TryEnterWriteLockCore(timeout: crate::System::Threading::ReaderWriterLockSlim_TimeoutTracker) -> bool;
            inst fn TryEnterWriteLock_ReaderWriterLockSlim_TimeoutTracker1(timeout: crate::System::Threading::ReaderWriterLockSlim_TimeoutTracker) -> bool = "TryEnterWriteLock";
            inst fn TryEnterWriteLock_i32_0(millisecondsTimeout: i32) -> bool = "TryEnterWriteLock";
            inst fn WaitOnEvent(waitEvent: __il::Gc<crate::System::Threading::EventWaitHandle>, numWaiters: __il::ByRefMut<u32>, timeout: crate::System::Threading::ReaderWriterLockSlim_TimeoutTracker, isWriteWaiter: bool) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_LockRecursionPolicy1(recursionPolicy: crate::System::Threading::LockRecursionPolicy) = ".ctor";
            inst fn get_IsReadLockHeld() -> bool;
            inst fn get_IsUpgradeableReadLockHeld() -> bool;
            inst fn get_IsWriteLockHeld() -> bool;
            inst fn get_RecursiveReadCount() -> i32;
            inst fn get_RecursiveUpgradeCount() -> i32;
            inst fn get_RecursiveWriteCount() -> i32;
            inst fn get_WaitingReadCount() -> i32;
            inst fn get_WaitingUpgradeCount() -> i32;
            inst fn get_WaitingWriteCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+ReaderWriterLockSlim+TimeoutTracker")]
cordl_type! {
    #[il2cpp("System.Threading", "ReaderWriterLockSlim/TimeoutTracker", feature = "System+Threading+ReaderWriterLockSlim+TimeoutTracker")]
    struct ReaderWriterLockSlim_TimeoutTracker {
        fields {
            pub m_total: i32,
            pub m_start: i32,
        }
        methods {
            inst fn _ctor(millisecondsTimeout: i32) = ".ctor";
            inst fn get_IsExpired() -> bool;
            inst fn get_RemainingMilliseconds() -> i32;
        }
    }
}
