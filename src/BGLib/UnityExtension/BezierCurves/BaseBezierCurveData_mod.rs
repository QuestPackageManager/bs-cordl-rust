use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+BaseBezierCurveData")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "BaseBezierCurveData", feature = "BGLib+UnityExtension+BezierCurves+BaseBezierCurveData")]
    class BaseBezierCurveData: __il::Il2CppObject, contract = BaseBezierCurveData_Methods {
        fields {
            pub _startControlPointDelta: crate::UnityEngine::Vector3,
            pub _endControlPointDelta: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_endControlPoint() -> crate::UnityEngine::Vector3;
            abstract(5) fn get_endPoint() -> crate::UnityEngine::Vector3;
            inst fn get_startControlPoint() -> crate::UnityEngine::Vector3;
            abstract(4) fn get_startPoint() -> crate::UnityEngine::Vector3;
            inst fn set_endControlPoint(value: crate::UnityEngine::Vector3);
            inst fn set_startControlPoint(value: crate::UnityEngine::Vector3);
        }
    }
}
