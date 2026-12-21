use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Priority_Queue+FastPriorityQueue_1")]
cordl_type! {
    #[il2cpp("Priority_Queue", "FastPriorityQueue`1", feature = "Priority_Queue+FastPriorityQueue_1")]
    class FastPriorityQueue_1<T>: __il::Il2CppObject {
        implements {
            crate::Priority_Queue::IFixedSizePriorityQueue_2<T, f32>,
            crate::Priority_Queue::IPriorityQueue_2<T, f32>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _numNodes: i32,
            pub _nodes: __il::Gc<__il::Il2CppArray<T>>,
        }
        methods {
            inst fn CascadeDown(node: T);
            inst fn CascadeUp(node: T);
            inst fn Clear();
            inst fn Contains(node: T) -> bool;
            inst fn Dequeue() -> T;
            inst fn Enqueue(node: T, priority: f32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn HasHigherOrEqualPriority(higher: T, lower: T) -> bool;
            inst fn HasHigherPriority(higher: T, lower: T) -> bool;
            inst fn IsValidQueue() -> bool;
            ctor fn New(maxNodes: i32);
            inst fn OnNodeUpdated(node: T);
            inst fn Remove(node: T);
            inst fn ResetNode(node: T);
            inst fn Resize(maxNodes: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn UpdatePriority(node: T, priority: f32);
            inst fn _ctor(maxNodes: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_First() -> T;
            inst fn get_MaxSize() -> i32;
        }
    }
}
