use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+EnvironmentDepth+DepthFrameDesc")]
cordl_type! {
    #[il2cpp("Meta.XR.EnvironmentDepth", "DepthFrameDesc", feature = "Meta+XR+EnvironmentDepth+DepthFrameDesc")]
    struct DepthFrameDesc {
        fields {
            pub createPoseLocation: crate::UnityEngine::Vector3,
            pub createPoseRotation: crate::UnityEngine::Quaternion,
            pub fovLeftAngleTangent: f32,
            pub fovRightAngleTangent: f32,
            pub fovTopAngleTangent: f32,
            pub fovDownAngleTangent: f32,
            pub nearZ: f32,
            pub farZ: f32,
        }
    }
}
