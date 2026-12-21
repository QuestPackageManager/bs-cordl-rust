use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Priority_Queue+GenericPriorityQueueNode_1")]
cordl_type! {
    #[il2cpp("Priority_Queue", "GenericPriorityQueueNode`1", feature = "Priority_Queue+GenericPriorityQueueNode_1")]
    class GenericPriorityQueueNode_1<TPriority>: __il::Il2CppObject {
        fields {
            pub _Priority_k__BackingField: TPriority,
            pub _QueueIndex_k__BackingField: i32,
            pub _InsertionIndex_k__BackingField: i64,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_InsertionIndex() -> i64;
            inst fn get_Priority() -> TPriority;
            inst fn get_QueueIndex() -> i32;
            inst fn set_InsertionIndex(value: i64);
            inst fn set_Priority(value: TPriority);
            inst fn set_QueueIndex(value: i32);
        }
    }
}
