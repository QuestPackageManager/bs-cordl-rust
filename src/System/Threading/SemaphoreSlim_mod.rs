use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+SemaphoreSlim")]
cordl_type! {
    #[il2cpp("System.Threading", "SemaphoreSlim", feature = "System+Threading+SemaphoreSlim")]
    class SemaphoreSlim: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_currentCount: i32,
            pub m_maxCount: i32,
            pub m_waitCount: i32,
            pub m_lockObj: __il::Gc<__il::Il2CppObject>,
            pub m_waitHandle: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub m_asyncHead: __il::Gc<crate::System::Threading::SemaphoreSlim_TaskNode>,
            pub m_asyncTail: __il::Gc<crate::System::Threading::SemaphoreSlim_TaskNode>,
        }
        types {
            #[cfg(feature = "System+Threading+SemaphoreSlim+TaskNode")]
            pub TaskNode = crate::System::Threading::SemaphoreSlim_TaskNode;
        }
        methods {
            static fn CancellationTokenCanceledEventHandler(obj: __il::Gc<__il::Il2CppObject>);
            inst fn CheckDispose();
            inst fn CreateAndAddAsyncWaiter() -> __il::Gc<crate::System::Threading::SemaphoreSlim_TaskNode>;
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn GetResourceString(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_i32_0(initialCount: i32);
            ctor fn New_i32_1(initialCount: i32, maxCount: i32);
            static fn QueueWaiterTask(waiterTask: __il::Gc<crate::System::Threading::SemaphoreSlim_TaskNode>);
            inst fn Release_0() -> i32 = "Release";
            inst fn Release_i32_1(releaseCount: i32) -> i32 = "Release";
            inst fn RemoveAsyncWaiter(task: __il::Gc<crate::System::Threading::SemaphoreSlim_TaskNode>) -> bool;
            inst fn WaitAsync_0() -> __il::Gc<crate::System::Threading::Tasks::Task> = "WaitAsync";
            inst fn WaitAsync_CancellationToken1(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WaitAsync";
            inst fn WaitAsync_i32_CancellationToken2(millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>> = "WaitAsync";
            inst fn WaitUntilCountOrTimeout(millisecondsTimeout: i32, startTime: u32, cancellationToken: crate::System::Threading::CancellationToken) -> bool;
            inst fn WaitUntilCountOrTimeoutAsync(asyncWaiter: __il::Gc<crate::System::Threading::SemaphoreSlim_TaskNode>, millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn Wait_0() = "Wait";
            inst fn Wait_i32_1(millisecondsTimeout: i32) -> bool = "Wait";
            inst fn Wait_i32_CancellationToken2(millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken) -> bool = "Wait";
            inst fn _ctor_i32_0(initialCount: i32) = ".ctor";
            inst fn _ctor_i32_1(initialCount: i32, maxCount: i32) = ".ctor";
            inst fn get_CurrentCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+SemaphoreSlim+TaskNode")]
cordl_type! {
    #[il2cpp("System.Threading", "SemaphoreSlim/TaskNode", feature = "System+Threading+SemaphoreSlim+TaskNode")]
    class SemaphoreSlim_TaskNode: crate::System::Threading::Tasks::Task_1<bool> {
        implements {
            crate::System::Threading::IThreadPoolWorkItem,
        }
        fields {
            pub Prev: __il::Gc<crate::System::Threading::SemaphoreSlim_TaskNode>,
            pub Next: __il::Gc<crate::System::Threading::SemaphoreSlim_TaskNode>,
        }
        methods {
            ctor fn New();
            inst fn System_Threading_IThreadPoolWorkItem_ExecuteWorkItem() = "System.Threading.IThreadPoolWorkItem.ExecuteWorkItem";
            inst fn System_Threading_IThreadPoolWorkItem_MarkAborted(tae: __il::Gc<crate::System::Threading::ThreadAbortException>) = "System.Threading.IThreadPoolWorkItem.MarkAborted";
            inst fn _ctor() = ".ctor";
        }
    }
}
