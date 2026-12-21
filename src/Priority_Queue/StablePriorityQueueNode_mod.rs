use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Priority_Queue+StablePriorityQueueNode")]
cordl_type! {
    #[il2cpp("Priority_Queue", "StablePriorityQueueNode", feature = "Priority_Queue+StablePriorityQueueNode")]
    class StablePriorityQueueNode: crate::Priority_Queue::FastPriorityQueueNode {
        fields {
            pub _InsertionIndex_k__BackingField: i64,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_InsertionIndex() -> i64;
            inst fn set_InsertionIndex(value: i64);
        }
    }
}
