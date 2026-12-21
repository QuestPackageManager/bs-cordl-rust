use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Priority_Queue+FastPriorityQueueNode")]
cordl_type! {
    #[il2cpp("Priority_Queue", "FastPriorityQueueNode", feature = "Priority_Queue+FastPriorityQueueNode")]
    class FastPriorityQueueNode: __il::Il2CppObject {
        fields {
            pub _Priority_k__BackingField: f32,
            pub _QueueIndex_k__BackingField: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Priority() -> f32;
            inst fn get_QueueIndex() -> i32;
            inst fn set_Priority(value: f32);
            inst fn set_QueueIndex(value: i32);
        }
    }
}
