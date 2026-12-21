use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Spline")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Spline", feature = "UnityEngine+ProBuilder+Spline")]
    class Spline: __il::Il2CppObject {
        methods {
            static fn Extrude__cordl_bool_ByRefMut_IList_1_2(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>, radius: f32, radiusRows: i32, closeLoop: bool, smooth: bool, target: __il::ByRefMut<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>, pointRotations: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Quaternion>>) = "Extrude";
            static fn Extrude_i32__cordl_bool0(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ProBuilder::BezierPoint>>, radius: f32, columns: i32, rows: i32, closeLoop: bool, smooth: bool) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh> = "Extrude";
            static fn Extrude_i32__cordl_bool_ByRefMut1(bezierPoints: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ProBuilder::BezierPoint>>, radius: f32, columns: i32, rows: i32, closeLoop: bool, smooth: bool, target: __il::ByRefMut<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>) = "Extrude";
            static fn GetControlPoints(bezierPoints: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ProBuilder::BezierPoint>>, subdivisionsPerSegment: i32, closeLoop: bool, rotations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Quaternion>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>;
            static fn GetRingRotation(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>, i: i32, closeLoop: bool, secant: __il::ByRefMut<f32>) -> crate::UnityEngine::Quaternion;
            static fn VertexRing(orientation: crate::UnityEngine::Quaternion, offset: crate::UnityEngine::Vector3, radius: f32, segments: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
        }
    }
}
