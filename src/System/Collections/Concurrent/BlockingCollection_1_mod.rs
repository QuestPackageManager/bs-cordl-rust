use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Concurrent+BlockingCollection_1")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "BlockingCollection`1", feature = "System+Collections+Concurrent+BlockingCollection_1")]
    class BlockingCollection_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        fields {
            pub _collection: __il::Gc<crate::System::Collections::Concurrent::IProducerConsumerCollection_1<T>>,
            pub _boundedCapacity: i32,
            pub _freeNodes: __il::Gc<crate::System::Threading::SemaphoreSlim>,
            pub _occupiedNodes: __il::Gc<crate::System::Threading::SemaphoreSlim>,
            pub _isDisposed: bool,
            pub _consumersCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _producersCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _currentAdders: i32,
        }
        methods {
            inst fn Add(item: T);
            inst fn CancelWaitingConsumers();
            inst fn CancelWaitingProducers();
            inst fn CheckDisposed();
            inst fn CompleteAdding();
            inst fn Dispose_0() = "Dispose";
            virtual(12) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn Initialize(collection: __il::Gc<crate::System::Collections::Concurrent::IProducerConsumerCollection_1<T>>, boundedCapacity: i32, collectionCount: i32);
            ctor fn New_0();
            ctor fn New_IProducerConsumerCollection_1_1(collection: __il::Gc<crate::System::Collections::Concurrent::IProducerConsumerCollection_1<T>>);
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn Take() -> T;
            inst fn TryAddWithNoTimeValidation(item: T, millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken) -> bool;
            inst fn TryTake(item: __il::ByRefMut<T>, millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken) -> bool;
            inst fn TryTakeWithNoTimeValidation(item: __il::ByRefMut<T>, millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken, combinedTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>) -> bool;
            static fn ValidateMillisecondsTimeout(millisecondsTimeout: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IProducerConsumerCollection_1_1(collection: __il::Gc<crate::System::Collections::Concurrent::IProducerConsumerCollection_1<T>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsAddingCompleted() -> bool;
            inst fn get_IsCompleted() -> bool;
        }
    }
}
