use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CubicBezierHelper")]
cordl_type! {
    #[il2cpp("", "CubicBezierHelper", feature = "CubicBezierHelper")]
    class CubicBezierHelper: __il::Il2CppObject {
        methods {
            static fn EstimateCurveLength(p0: __il::ByRef<crate::UnityEngine::Vector3>, p1: __il::ByRef<crate::UnityEngine::Vector3>, p2: __il::ByRef<crate::UnityEngine::Vector3>, p3: __il::ByRef<crate::UnityEngine::Vector3>) -> f32;
            static fn EvaluateCurve(a1: __il::ByRef<crate::UnityEngine::Vector3>, c1: __il::ByRef<crate::UnityEngine::Vector3>, c2: __il::ByRef<crate::UnityEngine::Vector3>, a2: __il::ByRef<crate::UnityEngine::Vector3>, t: f32) -> crate::UnityEngine::Vector3;
            static fn EvaluateCurveDerivative(a1: __il::ByRef<crate::UnityEngine::Vector3>, c1: __il::ByRef<crate::UnityEngine::Vector3>, c2: __il::ByRef<crate::UnityEngine::Vector3>, a2: __il::ByRef<crate::UnityEngine::Vector3>, t: f32) -> crate::UnityEngine::Vector3;
            static fn EvaluateCurveSecondDerivative(a1: __il::ByRef<crate::UnityEngine::Vector3>, c1: __il::ByRef<crate::UnityEngine::Vector3>, c2: __il::ByRef<crate::UnityEngine::Vector3>, a2: __il::ByRef<crate::UnityEngine::Vector3>, t: f32) -> crate::UnityEngine::Vector3;
            static fn Normal(a1: __il::ByRef<crate::UnityEngine::Vector3>, c1: __il::ByRef<crate::UnityEngine::Vector3>, c2: __il::ByRef<crate::UnityEngine::Vector3>, a2: __il::ByRef<crate::UnityEngine::Vector3>, t: f32) -> crate::UnityEngine::Vector3;
            static fn SplitCurve(points: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, t: f32);
        }
    }
}
