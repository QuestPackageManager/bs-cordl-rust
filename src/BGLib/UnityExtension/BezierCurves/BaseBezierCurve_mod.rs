use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+BaseBezierCurve")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "BaseBezierCurve", feature = "BGLib+UnityExtension+BezierCurves+BaseBezierCurve")]
    class BaseBezierCurve: crate::UnityEngine::MonoBehaviour, contract = BaseBezierCurve_Methods, marker = UnityObject {
        methods {
            inst fn Evaluate(current: f32) -> crate::UnityEngine::Vector3;
            abstract(5) fn GetBezierCurveData() -> crate::BGLib::UnityExtension::BezierCurves::CurveData;
            ctor fn New();
            abstract(6) fn SetBezierCurveData(data: crate::BGLib::UnityExtension::BezierCurves::CurveData);
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_isReady() -> bool;
        }
    }
}
