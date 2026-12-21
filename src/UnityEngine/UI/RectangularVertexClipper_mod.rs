use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+RectangularVertexClipper")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "RectangularVertexClipper", feature = "UnityEngine+UI+RectangularVertexClipper")]
    class RectangularVertexClipper: __il::Il2CppObject {
        fields {
            pub m_WorldCorners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub m_CanvasCorners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
        }
        methods {
            inst fn GetCanvasRect(t: __il::Gc<crate::UnityEngine::RectTransform>, c: __il::Gc<crate::UnityEngine::Canvas>) -> crate::UnityEngine::Rect;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
