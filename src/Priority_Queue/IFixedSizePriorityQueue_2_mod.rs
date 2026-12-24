use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Priority_Queue+IFixedSizePriorityQueue_2")]
cordl_type! {
    #[il2cpp("Priority_Queue", "IFixedSizePriorityQueue`2", feature = "Priority_Queue+IFixedSizePriorityQueue_2")]
    interface IFixedSizePriorityQueue_2<TItem, TPriority>, contract = IFixedSizePriorityQueue_2_Methods {
        implements {
            crate::Priority_Queue::IPriorityQueue_2<TItem, TPriority>,
            crate::System::Collections::Generic::IEnumerable_1<TItem>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(2) fn ResetNode(node: TItem);
            virtual(0) fn Resize(maxNodes: i32);
            virtual(1) fn get_MaxSize() -> i32;
        }
    }
}
