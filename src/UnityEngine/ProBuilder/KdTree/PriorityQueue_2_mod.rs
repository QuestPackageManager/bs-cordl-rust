use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+PriorityQueue_2")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree", "PriorityQueue`2", feature = "UnityEngine+ProBuilder+KdTree+PriorityQueue_2")]
    class PriorityQueue_2<TItem, TPriority>: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ProBuilder::KdTree::IPriorityQueue_2<TItem, TPriority>,
        }
        fields {
            pub priorityMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TPriority>>,
            pub queue: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::KdTree::ItemPriority_2<TItem, TPriority>>>,
            pub capacity: i32,
            pub count: i32,
        }
        methods {
            inst fn Dequeue() -> TItem;
            inst fn Enqueue(item: TItem, priority: TPriority);
            inst fn ExpandCapacity();
            inst fn GetHighest() -> TItem;
            inst fn GetHighestPriority() -> TPriority;
            ctor fn New(capacity: i32, priorityMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TPriority>>);
            inst fn ReorderItem(index: i32, direction: i32);
            inst fn _ctor(capacity: i32, priorityMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TPriority>>) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
