use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BezierSplineEvaluator")]
cordl_type! {
    #[il2cpp("", "BezierSplineEvaluator", feature = "BezierSplineEvaluator")]
    class BezierSplineEvaluator: __il::Il2CppObject {
        fields {
            pub _segments: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BezierCurve>>,
            pub _currentSegmentIndex: i32,
        }
        consts {
            kSlightAboveOne: f32 = 1.0005f32;
            kSlightBelowZero: f32 = -0.0005f32;
        }
        types {
            #[cfg(feature = "BezierSplineEvaluator+CubicSolveResult")]
            pub CubicSolveResult = crate::GlobalNamespace::BezierSplineEvaluator_CubicSolveResult;
        }
        methods {
            static fn CubeRoot(x: f32) -> f32;
            inst fn Evaluate(t: f32) -> crate::UnityEngine::Vector3;
            inst fn EvaluateFirstDerivation(t: f32) -> crate::UnityEngine::Vector3;
            inst fn EvaluatePosition(_cordl_time: f32) -> crate::UnityEngine::Vector3;
            inst fn EvaluateSecondDerivation(t: f32) -> crate::UnityEngine::Vector3;
            inst fn GetTForSegment(segmentIndex: i32, _cordl_time: f32) -> f32;
            inst fn GetTimeValuesForSegment(segmentIndex: i32, t0Value: __il::ByRefMut<f32>, t1Value: __il::ByRefMut<f32>);
            ctor fn New(spline: __il::Gc<crate::GlobalNamespace::BezierSpline>);
            inst fn OffsetSegmentAndGetT(_cordl_time: f32) -> f32;
            inst fn OffsetStartIndexToDistance(_cordl_time: f32);
            static fn SolveCubic(a: f32, b: f32, c: f32, d: f32) -> crate::GlobalNamespace::BezierSplineEvaluator_CubicSolveResult;
            inst fn _ctor(spline: __il::Gc<crate::GlobalNamespace::BezierSpline>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BezierSplineEvaluator+CubicSolveResult")]
cordl_type! {
    #[il2cpp("", "BezierSplineEvaluator/CubicSolveResult", feature = "BezierSplineEvaluator+CubicSolveResult")]
    struct BezierSplineEvaluator_CubicSolveResult {
        fields {
            pub numberOfSolutions: i32,
            pub solution1: f32,
            pub solution2: f32,
            pub solution3: f32,
        }
        methods {
            inst fn _ctor_f32_0(solution1: f32) = ".ctor";
            inst fn _ctor_f32_1(solution1: f32, solution2: f32) = ".ctor";
            inst fn _ctor_f32_f32_2(solution1: f32, solution2: f32, solution3: f32) = ".ctor";
        }
    }
}
