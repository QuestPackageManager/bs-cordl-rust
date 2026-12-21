use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Priority_Queue+SimplePriorityQueue_2")]
cordl_type! {
    #[il2cpp("Priority_Queue", "SimplePriorityQueue`2", feature = "Priority_Queue+SimplePriorityQueue_2")]
    class SimplePriorityQueue_2<TItem, TPriority>: __il::Il2CppObject {
        implements {
            crate::Priority_Queue::IPriorityQueue_2<TItem, TPriority>,
            crate::System::Collections::Generic::IEnumerable_1<TItem>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _queue: __il::Gc<crate::Priority_Queue::GenericPriorityQueue_2<__il::Gc<crate::Priority_Queue::SimplePriorityQueue_2_SimpleNode<TItem, TPriority>>, TPriority>>,
            pub _itemToNodesCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TItem, __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Priority_Queue::SimplePriorityQueue_2_SimpleNode<TItem, TPriority>>>>>>,
            pub _nullNodesCache: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Priority_Queue::SimplePriorityQueue_2_SimpleNode<TItem, TPriority>>>>,
        }
        consts {
            INITIAL_QUEUE_SIZE: i32 = 10i32;
        }
        types {
            #[cfg(feature = "Priority_Queue+SimplePriorityQueue_2+SimpleNode")]
            pub SimpleNode = crate::Priority_Queue::SimplePriorityQueue_2_SimpleNode<TItem, TPriority>;
        }
        methods {
            inst fn AddToNodeCache(node: __il::Gc<crate::Priority_Queue::SimplePriorityQueue_2_SimpleNode<TItem, TPriority>>);
            inst fn Clear();
            inst fn Contains(item: TItem) -> bool;
            inst fn Dequeue() -> TItem;
            inst fn Enqueue(item: TItem, priority: TPriority);
            inst fn EnqueueNoLockOrCache(item: TItem, priority: TPriority) -> __il::Gc<crate::Priority_Queue::SimplePriorityQueue_2_SimpleNode<TItem, TPriority>>;
            inst fn EnqueueWithoutDuplicates(item: TItem, priority: TPriority) -> bool;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TItem>>;
            inst fn GetExistingNode(item: TItem) -> __il::Gc<crate::Priority_Queue::SimplePriorityQueue_2_SimpleNode<TItem, TPriority>>;
            inst fn GetPriority(item: TItem) -> TPriority;
            inst fn IsValidQueue() -> bool;
            ctor fn New_0();
            ctor fn New_Comparison_1_2(priorityComparer: __il::Gc<crate::System::Comparison_1<TPriority>>);
            ctor fn New_Comparison_1_IEqualityComparer_1_5(priorityComparer: __il::Gc<crate::System::Comparison_1<TPriority>>, itemEquality: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TItem>>);
            ctor fn New_IComparer_1_1(priorityComparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TPriority>>);
            ctor fn New_IComparer_1_IEqualityComparer_1_4(priorityComparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TPriority>>, itemEquality: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TItem>>);
            ctor fn New_IEqualityComparer_1_3(itemEquality: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TItem>>);
            inst fn Remove(item: TItem);
            inst fn RemoveFromNodeCache(node: __il::Gc<crate::Priority_Queue::SimplePriorityQueue_2_SimpleNode<TItem, TPriority>>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryDequeue(first: __il::ByRefMut<TItem>) -> bool;
            inst fn TryFirst(first: __il::ByRefMut<TItem>) -> bool;
            inst fn TryGetPriority(item: TItem, priority: __il::ByRefMut<TPriority>) -> bool;
            inst fn TryRemove(item: TItem) -> bool;
            inst fn TryUpdatePriority(item: TItem, priority: TPriority) -> bool;
            inst fn UpdatePriority(item: TItem, priority: TPriority);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Comparison_1_2(priorityComparer: __il::Gc<crate::System::Comparison_1<TPriority>>) = ".ctor";
            inst fn _ctor_Comparison_1_IEqualityComparer_1_5(priorityComparer: __il::Gc<crate::System::Comparison_1<TPriority>>, itemEquality: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TItem>>) = ".ctor";
            inst fn _ctor_IComparer_1_1(priorityComparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TPriority>>) = ".ctor";
            inst fn _ctor_IComparer_1_IEqualityComparer_1_4(priorityComparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TPriority>>, itemEquality: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TItem>>) = ".ctor";
            inst fn _ctor_IEqualityComparer_1_3(itemEquality: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TItem>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_First() -> TItem;
        }
    }
}
// The parent, `crate::Priority_Queue::GenericPriorityQueueNode_1<TPriority>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_Priority_Queue+SimplePriorityQueue_2+SimpleNode")]
cordl_type! {
    #[il2cpp("Priority_Queue", "SimplePriorityQueue`2/SimpleNode", feature = "Priority_Queue+SimplePriorityQueue_2+SimpleNode")]
    class SimplePriorityQueue_2_SimpleNode<TItem, TPriority>: crate::Priority_Queue::GenericPriorityQueueNode_1<TPriority>, parent_fields = 0x10 {
        __cordl_parent__Priority_k__BackingField: TPriority,
        __cordl_parent__QueueIndex_k__BackingField: i32,
        __cordl_parent__InsertionIndex_k__BackingField: i64,
    } {
        fields {
            pub _Data_k__BackingField: TItem,
        }
        methods {
            ctor fn New(data: TItem);
            inst fn _ctor(data: TItem) = ".ctor";
            inst fn get_Data() -> TItem;
            inst fn set_Data(value: TItem);
        }
    }
}
