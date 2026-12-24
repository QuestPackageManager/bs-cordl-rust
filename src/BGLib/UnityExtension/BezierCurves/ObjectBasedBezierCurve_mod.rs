use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+ObjectBasedBezierCurve")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "ObjectBasedBezierCurve", feature = "BGLib+UnityExtension+BezierCurves+ObjectBasedBezierCurve")]
    class ObjectBasedBezierCurve: crate::BGLib::UnityExtension::BezierCurves::BaseBezierCurve_1<__il::Gc<crate::BGLib::UnityExtension::BezierCurves::ObjectBasedBezierCurveData>>, marker = UnityObject {
        methods {
            virtual(5) fn GetBezierCurveData() -> crate::BGLib::UnityExtension::BezierCurves::CurveData;
            ctor fn New();
            virtual(6) fn SetBezierCurveData(newValue: crate::BGLib::UnityExtension::BezierCurves::CurveData);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_isReady() -> bool;
        }
    }
}
