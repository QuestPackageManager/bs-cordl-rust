use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Concurrent+ConcurrentQueue_1")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "ConcurrentQueue`1", feature = "System+Collections+Concurrent+ConcurrentQueue_1")]
    class ConcurrentQueue_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Concurrent::IProducerConsumerCollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _crossSegmentLock: __il::Gc<__il::Il2CppObject>,
            pub _tail: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>,
            pub _head: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>,
        }
        types {
            #[cfg(feature = "System+Collections+Concurrent+ConcurrentQueue_1+Segment")]
            pub Segment = crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>;
        }
        methods {
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, index: i32);
            inst fn Enqueue(item: T);
            inst fn EnqueueSlow(item: T);
            inst fn Enumerate(head: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>, headHead: i32, tail: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>, tailTail: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            static fn GetCount_ConcurrentQueue_1_Segment_i32_1(head: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>, headHead: i32, tail: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>, tailTail: i32) -> i64 = "GetCount";
            static fn GetCount_i32_0(s: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>, head: i32, tail: i32) -> i32 = "GetCount";
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn GetItemWhenAvailable(segment: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>, i: i32) -> T;
            ctor fn New();
            inst fn SnapForObservation(head: __il::ByRefMut<__il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>>, headHead: __il::ByRefMut<i32>, tail: __il::ByRefMut<__il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>>, tailTail: __il::ByRefMut<i32>);
            inst fn System_Collections_Concurrent_IProducerConsumerCollection_T__TryAdd(item: T) -> bool = "System.Collections.Concurrent.IProducerConsumerCollection<T>.TryAdd";
            inst fn System_Collections_Concurrent_IProducerConsumerCollection_T__TryTake(item: __il::ByRefMut<T>) -> bool = "System.Collections.Concurrent.IProducerConsumerCollection<T>.TryTake";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn TryDequeue(result: __il::ByRefMut<T>) -> bool;
            inst fn TryDequeueSlow(item: __il::ByRefMut<T>) -> bool;
            inst fn TryPeek(result: __il::ByRefMut<T>, resultUsed: bool) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsEmpty() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Concurrent+ConcurrentQueue_1+Segment")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "ConcurrentQueue`1/Segment", feature = "System+Collections+Concurrent+ConcurrentQueue_1+Segment")]
    class ConcurrentQueue_1_Segment<T>: __il::Il2CppObject {
        fields {
            pub _slots: __il::Gc<__il::Il2CppArray<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment_Slot<T>>>,
            pub _slotsMask: i32,
            pub _headAndTail: crate::System::Collections::Concurrent::PaddedHeadAndTail,
            pub _preservedForObservation: bool,
            pub _frozenForEnqueues: bool,
            pub _nextSegment: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment<T>>,
        }
        types {
            #[cfg(feature = "System+Collections+Concurrent+ConcurrentQueue_1+Segment+Slot")]
            pub Slot = crate::System::Collections::Concurrent::ConcurrentQueue_1_Segment_Slot<T>;
        }
        methods {
            inst fn EnsureFrozenForEnqueues();
            ctor fn New(boundedLength: i32);
            inst fn TryDequeue(item: __il::ByRefMut<T>) -> bool;
            inst fn TryEnqueue(item: T) -> bool;
            inst fn TryPeek(result: __il::ByRefMut<T>, resultUsed: bool) -> bool;
            inst fn _ctor(boundedLength: i32) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_FreezeOffset() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Concurrent+ConcurrentQueue_1+Segment+Slot")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "ConcurrentQueue`1/Segment/Slot", feature = "System+Collections+Concurrent+ConcurrentQueue_1+Segment+Slot")]
    struct ConcurrentQueue_1_Segment_Slot<T> {
        fields {
            pub Item: T,
            pub SequenceNumber: i32,
        }
    }
}
