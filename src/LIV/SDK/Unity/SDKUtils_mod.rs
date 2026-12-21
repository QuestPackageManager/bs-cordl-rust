use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKUtils")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKUtils", feature = "LIV+SDK+Unity+SDKUtils")]
    class SDKUtils: __il::Il2CppObject {
        methods {
            static fn ApplyUserSpaceTransform(render: __il::Gc<crate::LIV::SDK::Unity::SDKRender>);
            static fn CleanCameraBehaviours(camera: __il::Gc<crate::UnityEngine::Camera>, excludeBehaviours: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            static fn ContainsFlag(flags: u64, flag: u64) -> bool;
            static fn CreateBridgeOutputFrame(render: __il::Gc<crate::LIV::SDK::Unity::SDKRender>);
            static fn CreateClipPlane(mesh: __il::Gc<crate::UnityEngine::Mesh>, resX: i32, resY: i32, useQuads: bool, skirtLength: f32);
            static fn CreateTexture(renderTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::RenderTexture>>, width: i32, height: i32, depth: i32, format: crate::UnityEngine::RenderTextureFormat) -> bool;
            static fn DestroyObject<T>(reference: __il::ByRefMut<T>) -> bool;
            static fn DestroyTexture(_renderTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::RenderTexture>>);
            static fn DisableStandardAssets(cameraInstance: __il::Gc<crate::UnityEngine::Camera>, behaviours: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::MonoBehaviour>>>>, wasBehaviourEnabled: __il::ByRefMut<__il::Gc<__il::Il2CppArray<bool>>>);
            static fn DisposeObject<T>(reference: __il::ByRefMut<T>) -> bool;
            static fn FeatureEnabled(features: crate::LIV::SDK::Unity::FEATURES, feature: crate::LIV::SDK::Unity::FEATURES) -> bool;
            static fn ForceForwardRendering(cameraInstance: __il::Gc<crate::UnityEngine::Camera>, clipPlaneMesh: __il::Gc<crate::UnityEngine::Mesh>, forceForwardRenderingMaterial: __il::Gc<crate::UnityEngine::Material>);
            static fn GetCameraPositionAndRotation(pose: crate::LIV::SDK::Unity::SDKPose, originLocalToWorldMatrix: crate::UnityEngine::Matrix4x4, position: __il::ByRefMut<crate::UnityEngine::Vector3>, rotation: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn GetColorSpace(renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>) -> crate::LIV::SDK::Unity::TEXTURE_COLOR_SPACE;
            static fn GetDevice() -> crate::LIV::SDK::Unity::TEXTURE_DEVICE;
            static fn GetReadWriteFromColorSpace(colorSpace: crate::LIV::SDK::Unity::TEXTURE_COLOR_SPACE) -> crate::UnityEngine::RenderTextureReadWrite;
            static fn GetRenderingPipeline(renderingPath: crate::UnityEngine::RenderingPath) -> crate::LIV::SDK::Unity::RENDERING_PIPELINE;
            static fn GetTrackedSpace(transform: __il::Gc<crate::UnityEngine::Transform>) -> crate::LIV::SDK::Unity::SDKTrackedSpace;
            static fn RestoreStandardAssets(behaviours: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::MonoBehaviour>>>>, wasBehaviourEnabled: __il::ByRefMut<__il::Gc<__il::Il2CppArray<bool>>>);
            static fn RotateQuaternionByMatrix(matrix: crate::UnityEngine::Matrix4x4, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Quaternion;
            static fn SetCamera(camera: __il::Gc<crate::UnityEngine::Camera>, cameraTransform: __il::Gc<crate::UnityEngine::Transform>, inputFrame: crate::LIV::SDK::Unity::SDKInputFrame, originLocalToWorldMatrix: crate::UnityEngine::Matrix4x4, layerMask: i32);
            static fn SetFlag(flags: u64, flag: u64, enabled: bool) -> u64;
            static fn get_GetDefaultColorSpace() -> crate::LIV::SDK::Unity::TEXTURE_COLOR_SPACE;
        }
    }
}
