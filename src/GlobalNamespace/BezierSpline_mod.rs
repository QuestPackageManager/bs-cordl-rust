use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BezierSpline")]
cordl_type! {
    #[il2cpp("", "BezierSpline", feature = "BezierSpline")]
    class BezierSpline: __il::Il2CppObject {
        fields {
            pub _segments: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BezierCurve>>,
            pub _sourceDataPoints: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
        }
        types {
            #[cfg(feature = "BezierSpline+ComputeControlPointsResults")]
            pub ComputeControlPointsResults = crate::GlobalNamespace::BezierSpline_ComputeControlPointsResults;
        }
        methods {
            inst fn AddArtificialStartAndFinishPoint();
            inst fn AddPoint(distance: f32, point: crate::UnityEngine::Vector2);
            inst fn Clear();
            inst fn ComputeControlPoints_0() = "ComputeControlPoints";
            inst fn ComputeControlPoints_List_1_1(k: __il::Gc<crate::System::Collections::Generic::List_1<f32>>) -> crate::GlobalNamespace::BezierSpline_ComputeControlPointsResults = "ComputeControlPoints";
            ctor fn New();
            inst fn SortSourceData();
            inst fn _ctor() = ".ctor";
            inst fn get_segments() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BezierCurve>>;
        }
    }
}
#[cfg(feature = "cordl_class_BezierSpline+ComputeControlPointsResults")]
cordl_type! {
    #[il2cpp("", "BezierSpline/ComputeControlPointsResults", feature = "BezierSpline+ComputeControlPointsResults")]
    struct BezierSpline_ComputeControlPointsResults {
        fields {
            pub p1: __il::Gc<__il::Il2CppArray<f32>>,
            pub p2: __il::Gc<__il::Il2CppArray<f32>>,
        }
        methods {
            inst fn _ctor(p1: __il::Gc<__il::Il2CppArray<f32>>, p2: __il::Gc<__il::Il2CppArray<f32>>) = ".ctor";
        }
    }
}
