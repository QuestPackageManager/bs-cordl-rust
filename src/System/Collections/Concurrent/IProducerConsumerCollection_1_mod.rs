use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Concurrent+IProducerConsumerCollection_1")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "IProducerConsumerCollection`1", feature = "System+Collections+Concurrent+IProducerConsumerCollection_1")]
    interface IProducerConsumerCollection_1<T>, contract = IProducerConsumerCollection_1_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(2) fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            virtual(0) fn TryAdd(item: T) -> bool;
            virtual(1) fn TryTake(item: __il::ByRefMut<T>) -> bool;
        }
    }
}
