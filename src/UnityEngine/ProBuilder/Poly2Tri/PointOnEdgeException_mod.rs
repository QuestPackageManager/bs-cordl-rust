use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+PointOnEdgeException")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "PointOnEdgeException", feature = "UnityEngine+ProBuilder+Poly2Tri+PointOnEdgeException")]
    class PointOnEdgeException: crate::System::NotImplementedException {
        fields {
            pub A: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>,
            pub B: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>,
            pub C: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>,
        }
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>, a: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, b: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, c: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>, a: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, b: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, c: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) = ".ctor";
        }
    }
}
