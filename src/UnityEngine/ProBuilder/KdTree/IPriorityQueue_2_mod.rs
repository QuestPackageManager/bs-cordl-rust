use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+IPriorityQueue_2")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree", "IPriorityQueue`2", feature = "UnityEngine+ProBuilder+KdTree+IPriorityQueue_2")]
    interface IPriorityQueue_2<TItem, TPriority>, contract = IPriorityQueue_2_Methods {
        methods {
            virtual(1) fn Dequeue() -> TItem;
            virtual(0) fn Enqueue(item: TItem, priority: TPriority);
            virtual(2) fn get_Count() -> i32;
        }
    }
}
