use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKRender")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKRender", feature = "LIV+SDK+Unity+SDKRender")]
    class SDKRender: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _clipPlaneCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub _combineAlphaCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub _captureTextureCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub _applyTextureCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub _optimizedRenderingCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub _clipPlaneCameraEvent: crate::UnityEngine::Rendering::CameraEvent,
            pub _optimizedRenderingCameraEvent: crate::UnityEngine::Rendering::CameraEvent,
            pub _clipPlaneMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _clipPlaneSimpleMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _clipPlaneSimpleDebugMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _clipPlaneComplexMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _clipPlaneComplexDebugMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _writeOpaqueToAlphaMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _combineAlphaMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _writeMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _forceForwardRenderingMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _backgroundRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _foregroundRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _optimizedRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _complexClipPlaneRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _liv: __il::Gc<crate::LIV::SDK::Unity::LIV>,
            pub _outputFrame: crate::LIV::SDK::Unity::SDKOutputFrame,
            pub _inputFrame: crate::LIV::SDK::Unity::SDKInputFrame,
            pub _resolution: crate::LIV::SDK::Unity::SDKResolution,
            pub _cameraInstance: __il::Gc<crate::UnityEngine::Camera>,
            pub _requestedPose: crate::LIV::SDK::Unity::SDKPose,
            pub _requestedPoseFrameIndex: i32,
        }
        methods {
            inst fn CreateAssets();
            inst fn CreateBackgroundTexture();
            inst fn CreateComplexClipPlaneTexture();
            inst fn CreateForegroundTexture();
            inst fn CreateOptimizedTexture();
            inst fn DestroyAssets();
            inst fn Dispose();
            inst fn GetClipPlaneMaterial(debugClipPlane: bool, complexClipPlane: bool, colorWriteMask: crate::UnityEngine::Rendering::ColorWriteMask) -> __il::Gc<crate::UnityEngine::Material>;
            inst fn GetGroundClipPlaneMaterial(debugClipPlane: bool, colorWriteMask: crate::UnityEngine::Rendering::ColorWriteMask) -> __il::Gc<crate::UnityEngine::Material>;
            inst fn InvokePostRenderBackground();
            inst fn InvokePostRenderForeground();
            inst fn InvokePreRender();
            inst fn InvokePreRenderBackground();
            inst fn InvokePreRenderForeground();
            inst fn IvokePostRender();
            ctor fn New(liv: __il::Gc<crate::LIV::SDK::Unity::LIV>);
            inst fn ReleaseBridgePoseControl();
            inst fn Render();
            inst fn RenderBackground();
            inst fn RenderForeground();
            inst fn RenderOptimized();
            inst fn SendTextureToBridge(texture: __il::Gc<crate::UnityEngine::RenderTexture>, id: crate::LIV::SDK::Unity::TEXTURE_ID);
            inst fn SetGroundPlane_Plane__cordl_bool1(plane: crate::UnityEngine::Plane, useLocalSpace: bool) = "SetGroundPlane";
            inst fn SetGroundPlane_Transform__cordl_bool2(transform: __il::Gc<crate::UnityEngine::Transform>, useLocalSpace: bool) = "SetGroundPlane";
            inst fn SetGroundPlane_f32_Vector3__cordl_bool0(distance: f32, normal: crate::UnityEngine::Vector3, useLocalSpace: bool) = "SetGroundPlane";
            inst fn SetPose(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, verticalFieldOfView: f32, useLocalSpace: bool) -> bool;
            inst fn UpdateBridgeInputFrame();
            inst fn UpdateBridgeResolution();
            inst fn UpdateCameraSettings();
            inst fn UpdateTextures();
            inst fn _ctor(liv: __il::Gc<crate::LIV::SDK::Unity::LIV>) = ".ctor";
            inst fn get_cameraInstance() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_cameraReference() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_canRenderBackground() -> bool;
            inst fn get_canRenderForeground() -> bool;
            inst fn get_canRenderOptimized() -> bool;
            inst fn get_canSetPose() -> bool;
            inst fn get_disableStandardAssets() -> bool;
            inst fn get_hmdCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_inputFrame() -> crate::LIV::SDK::Unity::SDKInputFrame;
            inst fn get_interlacedRendering() -> bool;
            inst fn get_liv() -> __il::Gc<crate::LIV::SDK::Unity::LIV>;
            inst fn get_localToWorldMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn get_outputFrame() -> crate::LIV::SDK::Unity::SDKOutputFrame;
            inst fn get_resolution() -> crate::LIV::SDK::Unity::SDKResolution;
            inst fn get_spectatorLayerMask() -> i32;
            inst fn get_stage() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_stageLocalToWorldMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn get_stageTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_useDeferredRendering() -> bool;
        }
    }
}
