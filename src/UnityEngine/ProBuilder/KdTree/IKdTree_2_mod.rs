use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+IKdTree_2")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree", "IKdTree`2", feature = "UnityEngine+ProBuilder+KdTree+IKdTree_2")]
    interface IKdTree_2<TKey, TValue>, contract = IKdTree_2_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn Add(point: __il::Gc<__il::Il2CppArray<TKey>>, value: TValue) -> bool;
            virtual(7) fn Clear();
            virtual(4) fn FindValue(value: TValue) -> __il::Gc<__il::Il2CppArray<TKey>>;
            virtual(2) fn FindValueAt(point: __il::Gc<__il::Il2CppArray<TKey>>) -> TValue;
            virtual(8) fn GetNearestNeighbours(point: __il::Gc<__il::Il2CppArray<TKey>>, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>>>;
            virtual(5) fn RadialSearch(center: __il::Gc<__il::Il2CppArray<TKey>>, radius: TKey, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>>>;
            virtual(6) fn RemoveAt(point: __il::Gc<__il::Il2CppArray<TKey>>);
            virtual(3) fn TryFindValue(value: TValue, point: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TKey>>>) -> bool;
            virtual(1) fn TryFindValueAt(point: __il::Gc<__il::Il2CppArray<TKey>>, value: __il::ByRefMut<TValue>) -> bool;
            virtual(9) fn get_Count() -> i32;
        }
    }
}
