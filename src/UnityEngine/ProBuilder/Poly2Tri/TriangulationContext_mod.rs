use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+TriangulationContext")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "TriangulationContext", feature = "UnityEngine+ProBuilder+Poly2Tri+TriangulationContext")]
    class TriangulationContext: __il::Il2CppObject, contract = TriangulationContext_Methods {
        fields {
            pub _DebugContext_k__BackingField: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationDebugContext>,
            pub Triangles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>,
            pub Points: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>,
            pub _TriangulationMode_k__BackingField: crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationMode,
            pub _Triangulatable_k__BackingField: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Triangulatable>,
            pub _StepCount_k__BackingField: i32,
            pub _IsDebugEnabled_k__BackingField: bool,
        }
        methods {
            virtual(7) fn Clear();
            inst fn Done();
            ctor fn New();
            abstract(6) fn NewConstraint(a: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, b: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationConstraint>;
            virtual(5) fn PrepareTriangulation(t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Triangulatable>);
            inst fn Update(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_Algorithm() -> crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationAlgorithm;
            inst fn get_DTDebugContext() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepDebugContext>;
            inst fn get_DebugContext() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationDebugContext>;
            virtual(8) fn get_IsDebugEnabled() -> bool;
            inst fn get_StepCount() -> i32;
            inst fn get_Triangulatable() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Triangulatable>;
            inst fn get_TriangulationMode() -> crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationMode;
            inst fn set_DebugContext(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationDebugContext>);
            virtual(9) fn set_IsDebugEnabled(value: bool);
            inst fn set_StepCount(value: i32);
            inst fn set_Triangulatable(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Triangulatable>);
            inst fn set_TriangulationMode(value: crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationMode);
        }
    }
}
