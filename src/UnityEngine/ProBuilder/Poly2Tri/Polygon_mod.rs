use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+Polygon")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "Polygon", feature = "UnityEngine+ProBuilder+Poly2Tri+Polygon")]
    class Polygon: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ProBuilder::Poly2Tri::Triangulatable,
        }
        fields {
            pub _points: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>,
            pub _steinerPoints: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>,
            pub _holes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>>>,
            pub _triangles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>,
            pub _last: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>,
        }
        methods {
            inst fn AddHole(poly: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>);
            inst fn AddPoint(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>);
            inst fn AddPoints(list: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>>>);
            inst fn AddSteinerPoint(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            inst fn AddSteinerPoints(points: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>);
            inst fn AddTriangle(t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>);
            inst fn AddTriangles(list: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>);
            inst fn ClearSteinerPoints();
            inst fn ClearTriangles();
            inst fn InsertPointAfter(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>, newPoint: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>);
            ctor fn New_IEnumerable_1_1(points: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>>>);
            ctor fn New_IList_1_0(points: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>>>);
            ctor fn New_Il2CppArray2(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>>>);
            inst fn Prepare(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext>);
            inst fn RemovePoint(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>);
            inst fn _ctor_IEnumerable_1_1(points: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>>>) = ".ctor";
            inst fn _ctor_IList_1_0(points: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>>>) = ".ctor";
            inst fn _ctor_Il2CppArray2(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>>>) = ".ctor";
            inst fn get_Holes() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>>>;
            inst fn get_Points() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>;
            inst fn get_Triangles() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>;
            inst fn get_TriangulationMode() -> crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationMode;
        }
    }
}
