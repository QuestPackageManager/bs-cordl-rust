use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+KdTreeNode_2")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree", "KdTreeNode`2", feature = "UnityEngine+ProBuilder+KdTree+KdTreeNode_2")]
    class KdTreeNode_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub Point: __il::Gc<__il::Il2CppArray<TKey>>,
            pub Value: TValue,
            pub Duplicates: __il::Gc<crate::System::Collections::Generic::List_1<TValue>>,
            pub LeftChild: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>,
            pub RightChild: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>,
        }
        methods {
            inst fn AddDuplicate(value: TValue);
            ctor fn New_0();
            ctor fn New_Il2CppArray_TValue1(point: __il::Gc<__il::Il2CppArray<TKey>>, value: TValue);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray_TValue1(point: __il::Gc<__il::Il2CppArray<TKey>>, value: TValue) = ".ctor";
            inst fn get_IsLeaf() -> bool;
            inst fn get_Item(compare: i32) -> __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>;
            inst fn set_Item(compare: i32, value: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::KdTreeNode_2<TKey, TValue>>);
        }
    }
}
