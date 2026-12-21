use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+KdTree_2")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree", "KdTree`2", feature = "UnityEngine+ProBuilder+KdTree+KdTree_2")]
    class KdTree_2<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>>,
            crate::System::Collections::IEnumerable,
            crate::UnityEngine::ProBuilder::KdTree::IKdTree_2<TKey, TValue>,
        }
        fields {
            pub dimensions: i32,
            pub typeMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TKey>>,
            pub root: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>,
            pub _AddDuplicateBehavior_k__BackingField: crate::UnityEngine::ProBuilder::KdTree::AddDuplicateBehavior,
            pub _Count_k__BackingField: i32,
        }
        methods {
            inst fn Add(point: __il::Gc<__il::Il2CppArray<TKey>>, value: TValue) -> bool;
            inst fn AddNearestNeighbours(node: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>, target: __il::Gc<__il::Il2CppArray<TKey>>, rect: crate::UnityEngine::ProBuilder::KdTree::HyperRect_1<TKey>, depth: i32, nearestNeighbours: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::NearestNeighbourList_2<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>, TKey>>, maxSearchRadiusSquared: TKey);
            inst fn AddNodeToStringBuilder(node: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>, sb: __il::Gc<crate::System::Text::StringBuilder>, depth: i32);
            inst fn AddNodesBalanced(nodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>>>, byDimension: i32, fromIndex: i32, toIndex: i32);
            inst fn AddNodesToList(node: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>, nodes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>>>);
            inst fn Balance();
            inst fn Clear();
            inst fn FindValue(value: TValue) -> __il::Gc<__il::Il2CppArray<TKey>>;
            inst fn FindValueAt(point: __il::Gc<__il::Il2CppArray<TKey>>) -> TValue;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>>>;
            inst fn GetNearestNeighbours(point: __il::Gc<__il::Il2CppArray<TKey>>, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>>>;
            static fn LoadFromFile(filename: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTree_2<TKey, TValue>>;
            ctor fn New_AddDuplicateBehavior1(dimensions: i32, typeMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TKey>>, addDuplicateBehavior: crate::UnityEngine::ProBuilder::KdTree::AddDuplicateBehavior);
            ctor fn New_i32_ITypeMath_1_0(dimensions: i32, typeMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TKey>>);
            inst fn RadialSearch(center: __il::Gc<__il::Il2CppArray<TKey>>, radius: TKey, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>>>;
            inst fn ReadChildNodes(removedNode: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>);
            inst fn RemoveAt(point: __il::Gc<__il::Il2CppArray<TKey>>);
            inst fn RemoveChildNodes(node: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>);
            inst fn SaveToFile(filename: __il::Gc<__il::Il2CppString>);
            inst fn SortNodesArray(nodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>>>, byDimension: i32, fromIndex: i32, toIndex: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryFindValue(value: TValue, point: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TKey>>>) -> bool;
            inst fn TryFindValueAt(point: __il::Gc<__il::Il2CppArray<TKey>>, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor_AddDuplicateBehavior1(dimensions: i32, typeMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TKey>>, addDuplicateBehavior: crate::UnityEngine::ProBuilder::KdTree::AddDuplicateBehavior) = ".ctor";
            inst fn _ctor_i32_ITypeMath_1_0(dimensions: i32, typeMath: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<TKey>>) = ".ctor";
            inst fn get_AddDuplicateBehavior() -> crate::UnityEngine::ProBuilder::KdTree::AddDuplicateBehavior;
            inst fn get_Count() -> i32;
            inst fn set_AddDuplicateBehavior(value: crate::UnityEngine::ProBuilder::KdTree::AddDuplicateBehavior);
            inst fn set_Count(value: i32);
        }
    }
}
