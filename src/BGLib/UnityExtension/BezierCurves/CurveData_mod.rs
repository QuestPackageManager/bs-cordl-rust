use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+CurveData")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "CurveData", feature = "BGLib+UnityExtension+BezierCurves+CurveData")]
    struct CurveData {
        fields {
            pub startPoint: crate::UnityEngine::Vector3,
            pub endPoint: crate::UnityEngine::Vector3,
            pub startControlPoint: crate::UnityEngine::Vector3,
            pub endControlPoint: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn Evaluate(t: f32) -> crate::UnityEngine::Vector3;
            static fn RotatePointAroundPivot(point: crate::UnityEngine::Vector3, pivot: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Vector3;
            inst fn RotatePointsAroundPivot(pivot: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion) -> crate::BGLib::UnityExtension::BezierCurves::CurveData;
        }
    }
}
