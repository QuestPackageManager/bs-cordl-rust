use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Priority_Queue+GenericPriorityQueue_2")]
cordl_type! {
    #[il2cpp("Priority_Queue", "GenericPriorityQueue`2", feature = "Priority_Queue+GenericPriorityQueue_2")]
    class GenericPriorityQueue_2<TItem, TPriority>: __il::Il2CppObject {
        implements {
            crate::Priority_Queue::IFixedSizePriorityQueue_2<TItem, TPriority>,
            crate::Priority_Queue::IPriorityQueue_2<TItem, TPriority>,
            crate::System::Collections::Generic::IEnumerable_1<TItem>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _numNodes: i32,
            pub _nodes: __il::Gc<__il::Il2CppArray<TItem>>,
            pub _numNodesEverEnqueued: i64,
            pub _comparer: __il::Gc<crate::System::Comparison_1<TPriority>>,
        }
        methods {
            inst fn CascadeDown(node: TItem);
            inst fn CascadeUp(node: TItem);
            inst fn Clear();
            inst fn Contains(node: TItem) -> bool;
            inst fn Dequeue() -> TItem;
            inst fn Enqueue(node: TItem, priority: TPriority);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TItem>>;
            inst fn HasHigherPriority(higher: TItem, lower: TItem) -> bool;
            inst fn IsValidQueue() -> bool;
            ctor fn New_Comparison_1_2(maxNodes: i32, comparer: __il::Gc<crate::System::Comparison_1<TPriority>>);
            ctor fn New_IComparer_1_1(maxNodes: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TPriority>>);
            ctor fn New_i32_0(maxNodes: i32);
            inst fn OnNodeUpdated(node: TItem);
            inst fn Remove(node: TItem);
            inst fn ResetNode(node: TItem);
            inst fn Resize(maxNodes: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn UpdatePriority(node: TItem, priority: TPriority);
            inst fn _ctor_Comparison_1_2(maxNodes: i32, comparer: __il::Gc<crate::System::Comparison_1<TPriority>>) = ".ctor";
            inst fn _ctor_IComparer_1_1(maxNodes: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TPriority>>) = ".ctor";
            inst fn _ctor_i32_0(maxNodes: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_First() -> TItem;
            inst fn get_MaxSize() -> i32;
        }
    }
}
