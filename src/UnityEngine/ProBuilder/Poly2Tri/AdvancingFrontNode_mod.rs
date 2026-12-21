use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+AdvancingFrontNode")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "AdvancingFrontNode", feature = "UnityEngine+ProBuilder+Poly2Tri+AdvancingFrontNode")]
    class AdvancingFrontNode: __il::Il2CppObject {
        fields {
            pub Next: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>,
            pub Prev: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>,
            pub Value: f64,
            pub Point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>,
            pub Triangle: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>,
        }
        methods {
            ctor fn New(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            inst fn _ctor(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) = ".ctor";
            inst fn get_HasNext() -> bool;
            inst fn get_HasPrev() -> bool;
        }
    }
}
