use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+TriangulationConstraint")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "TriangulationConstraint", feature = "UnityEngine+ProBuilder+Poly2Tri+TriangulationConstraint")]
    class TriangulationConstraint: __il::Il2CppObject {
        fields {
            pub P: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>,
            pub Q: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
