use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TrailElementCollection")]
cordl_type! {
    #[il2cpp("", "TrailElementCollection", feature = "TrailElementCollection")]
    class TrailElementCollection: __il::Il2CppObject {
        fields {
            pub _capacity: i32,
            pub _snapshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TrailElement>>>,
            pub _headIndex: i32,
            pub _totalDistance: f32,
        }
        types {
            #[cfg(feature = "TrailElementCollection+InterpolationState")]
            pub InterpolationState = crate::GlobalNamespace::TrailElementCollection_InterpolationState;
        }
        methods {
            inst fn GetElement(index: i32) -> __il::Gc<crate::GlobalNamespace::TrailElement>;
            inst fn InitSnapshots(defaultStartPosition: crate::UnityEngine::Vector3, defaultEndPosition: crate::UnityEngine::Vector3, _cordl_time: f32);
            inst fn Interpolate(t: f32, lerpState: __il::ByRefMut<crate::GlobalNamespace::TrailElementCollection_InterpolationState>, position: __il::ByRefMut<crate::UnityEngine::Vector3>, normal: __il::ByRefMut<crate::UnityEngine::Vector3>, _cordl_time: __il::ByRefMut<f32>);
            inst fn MoveTailToHead();
            ctor fn New(capacity: i32, defaultStartPosition: crate::UnityEngine::Vector3, defaultEndPosition: crate::UnityEngine::Vector3, _cordl_time: f32);
            inst fn SetHeadData(start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3, _cordl_time: f32);
            inst fn UpdateDistances();
            inst fn UpdateLerpState(t: f32, interpolationState: __il::ByRefMut<crate::GlobalNamespace::TrailElementCollection_InterpolationState>);
            inst fn _ctor(capacity: i32, defaultStartPosition: crate::UnityEngine::Vector3, defaultEndPosition: crate::UnityEngine::Vector3, _cordl_time: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TrailElementCollection+InterpolationState")]
cordl_type! {
    #[il2cpp("", "TrailElementCollection/InterpolationState", feature = "TrailElementCollection+InterpolationState")]
    struct TrailElementCollection_InterpolationState {
        fields {
            pub segmentIndex: i32,
            pub segmentLerp: f32,
        }
    }
}
