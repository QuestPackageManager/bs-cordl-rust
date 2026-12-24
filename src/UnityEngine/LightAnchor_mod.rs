use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightAnchor")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightAnchor", feature = "UnityEngine+LightAnchor")]
    class LightAnchor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_Distance: f32,
            pub m_FrameSpace: crate::UnityEngine::LightAnchor_UpDirection,
            pub m_AnchorPositionOverride: __il::Gc<crate::UnityEngine::Transform>,
            pub m_AnchorPositionOffset: crate::UnityEngine::Vector3,
            pub m_Yaw: f32,
            pub m_Pitch: f32,
            pub m_Roll: f32,
        }
        consts {
            k_ArcRadius: f32 = 5f32;
            k_AxisLength: f32 = 10f32;
            k_MaxDistance: f32 = 10000f32;
        }
        types {
            #[cfg(feature = "UnityEngine+LightAnchor+Axes")]
            pub Axes = crate::UnityEngine::LightAnchor_Axes;
            #[cfg(feature = "UnityEngine+LightAnchor+UpDirection")]
            pub UpDirection = crate::UnityEngine::LightAnchor_UpDirection;
        }
        methods {
            inst fn GetWorldSpaceAxes(camera: __il::Gc<crate::UnityEngine::Camera>, anchor: crate::UnityEngine::Vector3) -> crate::UnityEngine::LightAnchor_Axes;
            ctor fn New();
            static fn NormalizeAngleDegree(angle: f32) -> f32;
            inst fn OnDrawGizmosSelected();
            inst fn SynchronizeOnTransform(camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn Update();
            inst fn UpdateTransform_Camera0(camera: __il::Gc<crate::UnityEngine::Camera>, anchor: crate::UnityEngine::Vector3) = "UpdateTransform";
            inst fn UpdateTransform_Vector3_Vector3_Vector3_1(up: crate::UnityEngine::Vector3, right: crate::UnityEngine::Vector3, forward: crate::UnityEngine::Vector3, anchor: crate::UnityEngine::Vector3) = "UpdateTransform";
            inst fn _ctor() = ".ctor";
            inst fn get_anchorPosition() -> crate::UnityEngine::Vector3;
            inst fn get_anchorPositionOffset() -> crate::UnityEngine::Vector3;
            inst fn get_anchorPositionOverride() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_distance() -> f32;
            inst fn get_frameSpace() -> crate::UnityEngine::LightAnchor_UpDirection;
            inst fn get_pitch() -> f32;
            inst fn get_roll() -> f32;
            inst fn get_yaw() -> f32;
            inst fn set_anchorPositionOffset(value: crate::UnityEngine::Vector3);
            inst fn set_anchorPositionOverride(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_distance(value: f32);
            inst fn set_frameSpace(value: crate::UnityEngine::LightAnchor_UpDirection);
            inst fn set_pitch(value: f32);
            inst fn set_roll(value: f32);
            inst fn set_yaw(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LightAnchor+Axes")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightAnchor/Axes", feature = "UnityEngine+LightAnchor+Axes")]
    struct LightAnchor_Axes {
        fields {
            pub up: crate::UnityEngine::Vector3,
            pub right: crate::UnityEngine::Vector3,
            pub forward: crate::UnityEngine::Vector3,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LightAnchor+UpDirection")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightAnchor/UpDirection")]
    enum LightAnchor_UpDirection: i32 {
        Local = 1i32,
        World = 0i32,
    }
}
