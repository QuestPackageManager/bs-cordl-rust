use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ThreadPoolWorkQueue")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadPoolWorkQueue", feature = "System+Threading+ThreadPoolWorkQueue")]
    class ThreadPoolWorkQueue: __il::Il2CppObject {
        fields {
            pub queueHead: __il::Gc<crate::System::Threading::ThreadPoolWorkQueue_QueueSegment>,
            pub queueTail: __il::Gc<crate::System::Threading::ThreadPoolWorkQueue_QueueSegment>,
            pub numOutstandingThreadRequests: i32,
        }
        types {
            #[cfg(feature = "System+Threading+ThreadPoolWorkQueue+QueueSegment")]
            pub QueueSegment = crate::System::Threading::ThreadPoolWorkQueue_QueueSegment;
            #[cfg(feature = "System+Threading+ThreadPoolWorkQueue+SparseArray_1")]
            pub SparseArray_1<T> = crate::System::Threading::ThreadPoolWorkQueue_SparseArray_1<T>;
            #[cfg(feature = "System+Threading+ThreadPoolWorkQueue+WorkStealingQueue")]
            pub WorkStealingQueue = crate::System::Threading::ThreadPoolWorkQueue_WorkStealingQueue;
        }
        methods {
            inst fn Dequeue(tl: __il::Gc<crate::System::Threading::ThreadPoolWorkQueueThreadLocals>, callback: __il::ByRefMut<__il::Gc<crate::System::Threading::IThreadPoolWorkItem>>, missedSteal: __il::ByRefMut<bool>);
            static fn Dispatch() -> bool;
            inst fn Enqueue(callback: __il::Gc<crate::System::Threading::IThreadPoolWorkItem>, forceGlobal: bool);
            inst fn EnsureCurrentThreadHasQueue() -> __il::Gc<crate::System::Threading::ThreadPoolWorkQueueThreadLocals>;
            inst fn EnsureThreadRequested();
            inst fn LocalFindAndPop(callback: __il::Gc<crate::System::Threading::IThreadPoolWorkItem>) -> bool;
            inst fn MarkThreadRequestSatisfied();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+ThreadPoolWorkQueue+QueueSegment")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadPoolWorkQueue/QueueSegment", feature = "System+Threading+ThreadPoolWorkQueue+QueueSegment")]
    class ThreadPoolWorkQueue_QueueSegment: __il::Il2CppObject {
        fields {
            pub nodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::IThreadPoolWorkItem>>>,
            pub indexes: i32,
            pub Next: __il::Gc<crate::System::Threading::ThreadPoolWorkQueue_QueueSegment>,
        }
        methods {
            inst fn CompareExchangeIndexes(prevUpper: __il::ByRefMut<i32>, newUpper: i32, prevLower: __il::ByRefMut<i32>, newLower: i32) -> bool;
            inst fn GetIndexes(upper: __il::ByRefMut<i32>, lower: __il::ByRefMut<i32>);
            inst fn IsUsedUp() -> bool;
            ctor fn New();
            inst fn TryDequeue(node: __il::ByRefMut<__il::Gc<crate::System::Threading::IThreadPoolWorkItem>>) -> bool;
            inst fn TryEnqueue(node: __il::Gc<crate::System::Threading::IThreadPoolWorkItem>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+ThreadPoolWorkQueue+SparseArray_1")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadPoolWorkQueue/SparseArray`1", feature = "System+Threading+ThreadPoolWorkQueue+SparseArray_1")]
    class ThreadPoolWorkQueue_SparseArray_1<T>: __il::Il2CppObject {
        fields {
            pub m_array: __il::Gc<__il::Il2CppArray<T>>,
        }
        methods {
            inst fn Add(e: T) -> i32;
            ctor fn New(initialSize: i32);
            inst fn Remove(e: T);
            inst fn _ctor(initialSize: i32) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppArray<T>>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+ThreadPoolWorkQueue+WorkStealingQueue")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadPoolWorkQueue/WorkStealingQueue", feature = "System+Threading+ThreadPoolWorkQueue+WorkStealingQueue")]
    class ThreadPoolWorkQueue_WorkStealingQueue: __il::Il2CppObject {
        fields {
            pub m_array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::IThreadPoolWorkItem>>>,
            pub m_mask: i32,
            pub m_headIndex: i32,
            pub m_tailIndex: i32,
            pub m_foreignLock: crate::System::Threading::SpinLock,
        }
        methods {
            inst fn LocalFindAndPop(obj: __il::Gc<crate::System::Threading::IThreadPoolWorkItem>) -> bool;
            inst fn LocalPop(obj: __il::ByRefMut<__il::Gc<crate::System::Threading::IThreadPoolWorkItem>>) -> bool;
            inst fn LocalPush(obj: __il::Gc<crate::System::Threading::IThreadPoolWorkItem>);
            ctor fn New();
            inst fn TrySteal_ByRefMut_ByRefMut0(obj: __il::ByRefMut<__il::Gc<crate::System::Threading::IThreadPoolWorkItem>>, missedSteal: __il::ByRefMut<bool>) -> bool = "TrySteal";
            inst fn TrySteal_i32_1(obj: __il::ByRefMut<__il::Gc<crate::System::Threading::IThreadPoolWorkItem>>, missedSteal: __il::ByRefMut<bool>, millisecondsTimeout: i32) -> bool = "TrySteal";
            inst fn _ctor() = ".ctor";
        }
    }
}
