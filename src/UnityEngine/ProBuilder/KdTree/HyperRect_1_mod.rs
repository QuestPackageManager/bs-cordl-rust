use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+HyperRect_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree", "HyperRect`1", feature = "UnityEngine+ProBuilder+KdTree+HyperRect_1")]
    struct HyperRect_1<T> {
        fields {
            pub minPoint: __il::Gc<__il::Il2CppArray<T>>,
            pub maxPoint: __il::Gc<__il::Il2CppArray<T>>,
        }
        methods {
            inst fn Clone() -> crate::UnityEngine::ProBuilder::KdTree::HyperRect_1<T>;
            inst fn GetClosestPoint(toPoint: __il::Gc<__il::Il2CppArray<T>>, math: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<T>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn Infinite(dimensions: i32, math: __il::Gc<crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<T>>) -> crate::UnityEngine::ProBuilder::KdTree::HyperRect_1<T>;
            inst fn get_MaxPoint() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn get_MinPoint() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn set_MaxPoint(value: __il::Gc<__il::Il2CppArray<T>>);
            inst fn set_MinPoint(value: __il::Gc<__il::Il2CppArray<T>>);
        }
    }
}
