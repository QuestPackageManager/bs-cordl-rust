use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+BaseBezierCurve_1")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "BaseBezierCurve`1", feature = "BGLib+UnityExtension+BezierCurves+BaseBezierCurve_1")]
    class BaseBezierCurve_1<T>: crate::BGLib::UnityExtension::BezierCurves::BaseBezierCurve, contract = BaseBezierCurve_1_Methods, marker = UnityObject {
        fields {
            pub _bezierCurveData: T,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
