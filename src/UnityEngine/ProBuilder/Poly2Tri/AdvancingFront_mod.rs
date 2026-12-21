use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+AdvancingFront")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "AdvancingFront", feature = "UnityEngine+ProBuilder+Poly2Tri+AdvancingFront")]
    class AdvancingFront: __il::Il2CppObject {
        fields {
            pub Head: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>,
            pub Tail: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>,
            pub Search: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>,
        }
        methods {
            inst fn AddNode(node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            inst fn FindSearchNode(x: f64) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>;
            inst fn LocateNode_TriangulationPoint0(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode> = "LocateNode";
            inst fn LocateNode_f64_1(x: f64) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode> = "LocateNode";
            inst fn LocatePoint(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>;
            ctor fn New(head: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>, tail: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            inst fn RemoveNode(node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(head: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>, tail: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>) = ".ctor";
        }
    }
}
