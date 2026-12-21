use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+BaseBezierCurve")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "BaseBezierCurve", feature = "BGLib+UnityExtension+BezierCurves+BaseBezierCurve")]
    class BaseBezierCurve: crate::UnityEngine::MonoBehaviour {
        methods {
            inst fn Evaluate(current: f32) -> crate::UnityEngine::Vector3;
            virtual(5) fn GetBezierCurveData() -> crate::BGLib::UnityExtension::BezierCurves::CurveData;
            ctor fn New();
            virtual(6) fn SetBezierCurveData(data: crate::BGLib::UnityExtension::BezierCurves::CurveData);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_isReady() -> bool;
        }
    }
}
