use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Priority_Queue+IPriorityQueue_2")]
cordl_type! {
    #[il2cpp("Priority_Queue", "IPriorityQueue`2", feature = "Priority_Queue+IPriorityQueue_2")]
    interface IPriorityQueue_2<TItem, TPriority>, contract = IPriorityQueue_2_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TItem>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(2) fn Clear();
            virtual(3) fn Contains(node: TItem) -> bool;
            virtual(1) fn Dequeue() -> TItem;
            virtual(0) fn Enqueue(node: TItem, priority: TPriority);
            virtual(4) fn Remove(node: TItem);
            virtual(5) fn UpdatePriority(node: TItem, priority: TPriority);
            virtual(7) fn get_Count() -> i32;
            virtual(6) fn get_First() -> TItem;
        }
    }
}
