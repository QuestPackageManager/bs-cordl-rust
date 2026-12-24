use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+INearestNeighbourList_2")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree", "INearestNeighbourList`2", feature = "UnityEngine+ProBuilder+KdTree+INearestNeighbourList_2")]
    interface INearestNeighbourList_2<TItem, TDistance>, contract = INearestNeighbourList_2_Methods {
        methods {
            virtual(0) fn Add(item: TItem, distance: TDistance) -> bool;
            virtual(1) fn GetFurtherest() -> TItem;
            virtual(2) fn RemoveFurtherest() -> TItem;
            virtual(4) fn get_Count() -> i32;
            virtual(3) fn get_MaxCapacity() -> i32;
        }
    }
}
