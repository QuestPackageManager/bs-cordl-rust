use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QueueSet_1")]
cordl_type! {
    #[il2cpp("", "QueueSet`1", feature = "QueueSet_1")]
    class QueueSet_1<T>: __il::Il2CppObject {
        fields {
            pub _linkedList: __il::Gc<crate::System::Collections::Generic::LinkedList_1<T>>,
            pub _set: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>,
        }
        methods {
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn Dequeue() -> T;
            inst fn Enqueue(item: T) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
