use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+EnvironmentDepth+EnvironmentDepthUtils")]
cordl_type! {
    #[il2cpp("Meta.XR.EnvironmentDepth", "EnvironmentDepthUtils", feature = "Meta+XR+EnvironmentDepth+EnvironmentDepthUtils")]
    class EnvironmentDepthUtils: __il::Il2CppObject {
        methods {
            static fn CalculateDepthCameraMatrices(frameDesc: crate::Meta::XR::EnvironmentDepth::DepthFrameDesc, projMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, viewMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn CalculateReprojection(frameDesc: crate::Meta::XR::EnvironmentDepth::DepthFrameDesc) -> crate::UnityEngine::Matrix4x4;
            static fn ComputeNdcToLinearDepthParameters(near: f32, far: f32) -> crate::UnityEngine::Vector4;
        }
    }
}
