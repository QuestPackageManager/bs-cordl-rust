use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+TriangulationDebugContext")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "TriangulationDebugContext", feature = "UnityEngine+ProBuilder+Poly2Tri+TriangulationDebugContext")]
    class TriangulationDebugContext: __il::Il2CppObject, contract = TriangulationDebugContext_Methods {
        fields {
            pub _tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext>,
        }
        methods {
            abstract(4) fn Clear();
            ctor fn New(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext>);
            inst fn _ctor(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext>) = ".ctor";
        }
    }
}
