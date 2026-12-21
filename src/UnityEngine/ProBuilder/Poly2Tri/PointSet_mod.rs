use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+PointSet")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "PointSet", feature = "UnityEngine+ProBuilder+Poly2Tri+PointSet")]
    class PointSet: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ProBuilder::Poly2Tri::Triangulatable,
        }
        fields {
            pub _Points_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>,
            pub _Triangles_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>,
        }
        methods {
            inst fn AddTriangle(t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>);
            inst fn AddTriangles(list: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>);
            inst fn ClearTriangles();
            ctor fn New(points: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>);
            virtual(12) fn Prepare(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext>);
            inst fn _ctor(points: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>) = ".ctor";
            inst fn get_Points() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>;
            inst fn get_Triangles() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>;
            virtual(11) fn get_TriangulationMode() -> crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationMode;
            inst fn set_Points(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>);
            inst fn set_Triangles(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>);
        }
    }
}
