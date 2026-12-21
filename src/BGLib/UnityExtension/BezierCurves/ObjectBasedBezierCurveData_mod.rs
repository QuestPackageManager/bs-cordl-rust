use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+ObjectBasedBezierCurveData")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "ObjectBasedBezierCurveData", feature = "BGLib+UnityExtension+BezierCurves+ObjectBasedBezierCurveData")]
    class ObjectBasedBezierCurveData: crate::BGLib::UnityExtension::BezierCurves::BaseBezierCurveData {
        fields {
            pub _startPointTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _endPointTransform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_endPoint() -> crate::UnityEngine::Vector3;
            inst fn get_hasReferences() -> bool;
            virtual(4) fn get_startPoint() -> crate::UnityEngine::Vector3;
        }
    }
}
