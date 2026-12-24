use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TrackLaneRing")]
cordl_type! {
    #[il2cpp("", "TrackLaneRing", feature = "TrackLaneRing")]
    class TrackLaneRing: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _prevRotZ: f32,
            pub _rotZ: f32,
            pub _destRotZ: f32,
            pub _rotationSpeed: f32,
            pub _prevPosZ: f32,
            pub _posZ: f32,
            pub _destPosZ: f32,
            pub _moveSpeed: f32,
            pub _positionOffset: crate::UnityEngine::Vector3,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            inst fn FixedUpdateRing(fixedDeltaTime: f32);
            inst fn GetDestinationRotation() -> f32;
            inst fn GetRotation() -> f32;
            inst fn Init(position: crate::UnityEngine::Vector3, positionOffset: crate::UnityEngine::Vector3);
            inst fn LateUpdateRing(interpolationFactor: f32);
            ctor fn New();
            inst fn SetDestRotation(destRotZ: f32, rotateSpeed: f32);
            inst fn SetPosition(destPosZ: f32, moveSpeed: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_destRotZ() -> f32;
        }
    }
}
