use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+Triangulatable")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "Triangulatable", feature = "UnityEngine+ProBuilder+Poly2Tri+Triangulatable")]
    interface Triangulatable, contract = Triangulatable_Methods {
        methods {
            virtual(3) fn AddTriangle(t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>);
            virtual(4) fn AddTriangles(list: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>);
            virtual(5) fn ClearTriangles();
            virtual(0) fn Prepare(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext>);
            virtual(1) fn get_Points() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>;
            virtual(2) fn get_Triangles() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>;
            virtual(6) fn get_TriangulationMode() -> crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationMode;
        }
    }
}
