use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Concurrent+ConcurrentBag_1")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "ConcurrentBag`1", feature = "System+Collections+Concurrent+ConcurrentBag_1")]
    class ConcurrentBag_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Concurrent::IProducerConsumerCollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _locals: __il::Gc<crate::System::Threading::ThreadLocal_1<__il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>>>>,
            pub _workStealingQueues: __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>>,
            pub _emptyToNonEmptyListTransitionCount: i64,
        }
        types {
            #[cfg(feature = "System+Collections+Concurrent+ConcurrentBag_1+Enumerator")]
            pub Enumerator = crate::System::Collections::Concurrent::ConcurrentBag_1_Enumerator<T>;
            #[cfg(feature = "System+Collections+Concurrent+ConcurrentBag_1+WorkStealingQueue")]
            pub WorkStealingQueue = crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>;
        }
        methods {
            inst fn Add(item: T);
            inst fn Clear();
            inst fn CopyFromEachQueueToArray(array: __il::Gc<__il::Il2CppArray<T>>, index: i32) -> i32;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, index: i32);
            inst fn CreateWorkStealingQueueForCurrentThread() -> __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>>;
            inst fn FreezeBag(lockTaken: __il::ByRefMut<bool>);
            inst fn GetCurrentThreadWorkStealingQueue(forceCreate: bool) -> __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn GetUnownedWorkStealingQueue() -> __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>>;
            ctor fn New();
            inst fn System_Collections_Concurrent_IProducerConsumerCollection_T__TryAdd(item: T) -> bool = "System.Collections.Concurrent.IProducerConsumerCollection<T>.TryAdd";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn TrySteal(result: __il::ByRefMut<T>, take: bool) -> bool;
            inst fn TryStealFromTo(startInclusive: __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>>, endExclusive: __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>>, result: __il::ByRefMut<T>, take: bool) -> bool;
            inst fn TryTake(result: __il::ByRefMut<T>) -> bool;
            inst fn UnfreezeBag(lockTaken: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_DangerousCount() -> i32;
            inst fn get_GlobalQueuesLock() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Concurrent+ConcurrentBag_1+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "ConcurrentBag`1/Enumerator", feature = "System+Collections+Concurrent+ConcurrentBag_1+Enumerator")]
    class ConcurrentBag_1_Enumerator<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _array: __il::Gc<__il::Il2CppArray<T>>,
            pub _current: T,
            pub _index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(array: __il::Gc<__il::Il2CppArray<T>>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(array: __il::Gc<__il::Il2CppArray<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Concurrent+ConcurrentBag_1+WorkStealingQueue")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "ConcurrentBag`1/WorkStealingQueue", feature = "System+Collections+Concurrent+ConcurrentBag_1+WorkStealingQueue")]
    class ConcurrentBag_1_WorkStealingQueue<T>: __il::Il2CppObject {
        fields {
            pub _headIndex: i32,
            pub _tailIndex: i32,
            pub _array: __il::Gc<__il::Il2CppArray<T>>,
            pub _mask: i32,
            pub _addTakeCount: i32,
            pub _stealCount: i32,
            pub _currentOp: i32,
            pub _frozen: bool,
            pub _nextQueue: __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>>,
            pub _ownerThreadId: i32,
        }
        consts {
            InitialSize: i32 = 32i32;
            StartIndex: i32 = 0i32;
        }
        methods {
            inst fn DangerousCopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32) -> i32;
            inst fn LocalClear();
            inst fn LocalPush(item: T, emptyToNonEmptyListTransitionCount: __il::ByRefMut<i64>);
            ctor fn New(nextQueue: __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>>);
            inst fn TryLocalPop(result: __il::ByRefMut<T>) -> bool;
            inst fn TrySteal(result: __il::ByRefMut<T>, take: bool) -> bool;
            inst fn _ctor(nextQueue: __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1_WorkStealingQueue<T>>) = ".ctor";
            inst fn get_DangerousCount() -> i32;
        }
    }
}
