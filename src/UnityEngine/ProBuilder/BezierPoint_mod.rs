use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+BezierPoint")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "BezierPoint", feature = "UnityEngine+ProBuilder+BezierPoint")]
    struct BezierPoint {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub tangentIn: crate::UnityEngine::Vector3,
            pub tangentOut: crate::UnityEngine::Vector3,
            pub rotation: crate::UnityEngine::Quaternion,
        }
        methods {
            static fn CubicPosition(a: crate::UnityEngine::ProBuilder::BezierPoint, b: crate::UnityEngine::ProBuilder::BezierPoint, t: f32) -> crate::UnityEngine::Vector3;
            inst fn EnforceTangentMode(master: crate::UnityEngine::ProBuilder::BezierTangentDirection, mode: crate::UnityEngine::ProBuilder::BezierTangentMode);
            static fn GetLookDirection(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ProBuilder::BezierPoint>>, index: i32, previous: i32, next: i32) -> crate::UnityEngine::Vector3;
            static fn QuadraticPosition(a: crate::UnityEngine::ProBuilder::BezierPoint, b: crate::UnityEngine::ProBuilder::BezierPoint, t: f32) -> crate::UnityEngine::Vector3;
            inst fn SetPosition(position: crate::UnityEngine::Vector3);
            inst fn SetTangentIn(tangent: crate::UnityEngine::Vector3, mode: crate::UnityEngine::ProBuilder::BezierTangentMode);
            inst fn SetTangentOut(tangent: crate::UnityEngine::Vector3, mode: crate::UnityEngine::ProBuilder::BezierTangentMode);
            inst fn _ctor(position: crate::UnityEngine::Vector3, tangentIn: crate::UnityEngine::Vector3, tangentOut: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) = ".ctor";
        }
    }
}
