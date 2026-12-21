use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+NearestNeighbourList_2")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree", "NearestNeighbourList`2", feature = "UnityEngine+ProBuilder+KdTree+NearestNeighbourList_2")]
    class NearestNeighbourList_2<TItem, TDistance>: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ProBuilder::KdTree::INearestNeighbourList_2<TItem, TDistance>,
        }
        fields {
            pub queue: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::PriorityQueue_2<TItem, TDistance>>,
            pub distanceMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TDistance>>,
            pub maxCapacity: i32,
        }
        methods {
            inst fn Add(item: TItem, distance: TDistance) -> bool;
            inst fn GetFurtherest() -> TItem;
            inst fn GetFurtherestDistance() -> TDistance;
            ctor fn New(maxCapacity: i32, distanceMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TDistance>>);
            inst fn RemoveFurtherest() -> TItem;
            inst fn _ctor(maxCapacity: i32, distanceMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TDistance>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsCapacityReached() -> bool;
            inst fn get_MaxCapacity() -> i32;
        }
    }
}
