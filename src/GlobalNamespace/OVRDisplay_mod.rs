use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRDisplay")]
cordl_type! {
    #[il2cpp("", "OVRDisplay", feature = "OVRDisplay")]
    class OVRDisplay: __il::Il2CppObject {
        fields {
            pub needsConfigureTexture: bool,
            pub eyeDescs: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRDisplay_EyeRenderDesc>>,
            pub recenterRequested: bool,
            pub recenterRequestedFrameCount: i32,
            pub localTrackingSpaceRecenterCount: i32,
            pub RecenteredPose: __il::Gc<crate::System::Action>,
        }
        types {
            #[cfg(feature = "OVRDisplay+EyeFov")]
            pub EyeFov = crate::GlobalNamespace::OVRDisplay_EyeFov;
            #[cfg(feature = "OVRDisplay+EyeRenderDesc")]
            pub EyeRenderDesc = crate::GlobalNamespace::OVRDisplay_EyeRenderDesc;
            #[cfg(feature = "OVRDisplay+LatencyData")]
            pub LatencyData = crate::GlobalNamespace::OVRDisplay_LatencyData;
        }
        methods {
            inst fn ConfigureEyeDesc(eye: crate::UnityEngine::XR::XRNode);
            inst fn GetEyeRenderDesc(eye: crate::UnityEngine::XR::XRNode) -> crate::GlobalNamespace::OVRDisplay_EyeRenderDesc;
            ctor fn New();
            inst fn RecenterPose();
            inst fn Update();
            inst fn UpdateTextures();
            inst fn _ctor() = ".ctor";
            inst fn add_RecenteredPose(value: __il::Gc<crate::System::Action>);
            inst fn get_acceleration() -> crate::UnityEngine::Vector3;
            inst fn get_angularAcceleration() -> crate::UnityEngine::Vector3;
            inst fn get_angularVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_appFramerate() -> f32;
            inst fn get_displayFrequenciesAvailable() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn get_displayFrequency() -> f32;
            inst fn get_latency() -> crate::GlobalNamespace::OVRDisplay_LatencyData;
            inst fn get_recommendedMSAALevel() -> i32;
            inst fn get_velocity() -> crate::UnityEngine::Vector3;
            inst fn remove_RecenteredPose(value: __il::Gc<crate::System::Action>);
            inst fn set_displayFrequency(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRDisplay+EyeFov")]
cordl_type! {
    #[il2cpp("", "OVRDisplay/EyeFov", feature = "OVRDisplay+EyeFov")]
    struct OVRDisplay_EyeFov {
        fields {
            pub UpFov: f32,
            pub DownFov: f32,
            pub LeftFov: f32,
            pub RightFov: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDisplay+EyeRenderDesc")]
cordl_type! {
    #[il2cpp("", "OVRDisplay/EyeRenderDesc", feature = "OVRDisplay+EyeRenderDesc")]
    struct OVRDisplay_EyeRenderDesc {
        fields {
            pub resolution: crate::UnityEngine::Vector2,
            pub fov: crate::UnityEngine::Vector2,
            pub fullFov: crate::GlobalNamespace::OVRDisplay_EyeFov,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDisplay+LatencyData")]
cordl_type! {
    #[il2cpp("", "OVRDisplay/LatencyData", feature = "OVRDisplay+LatencyData")]
    struct OVRDisplay_LatencyData {
        fields {
            pub render: f32,
            pub timeWarp: f32,
            pub postPresent: f32,
            pub renderError: f32,
            pub timeWarpError: f32,
        }
    }
}
