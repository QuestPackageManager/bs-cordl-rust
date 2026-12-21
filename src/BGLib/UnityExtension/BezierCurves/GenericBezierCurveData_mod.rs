use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+GenericBezierCurveData")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "GenericBezierCurveData", feature = "BGLib+UnityExtension+BezierCurves+GenericBezierCurveData")]
    class GenericBezierCurveData: crate::BGLib::UnityExtension::BezierCurves::BaseBezierCurveData {
        fields {
            pub _startPoint: crate::UnityEngine::Vector3,
            pub _endPoint: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            static fn RotatePointAroundPivot(point: crate::UnityEngine::Vector3, pivot: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Vector3;
            inst fn RotatePointsAroundPivot(pivot: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion) -> __il::Gc<crate::BGLib::UnityExtension::BezierCurves::GenericBezierCurveData>;
            inst fn SetEndPoint(newValue: crate::UnityEngine::Vector3);
            inst fn SetStartPoint(newValue: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_endPoint() -> crate::UnityEngine::Vector3;
            virtual(4) fn get_startPoint() -> crate::UnityEngine::Vector3;
        }
    }
}
