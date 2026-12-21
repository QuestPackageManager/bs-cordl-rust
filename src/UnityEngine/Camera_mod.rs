use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Camera")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera", feature = "UnityEngine+Camera")]
    class Camera: crate::UnityEngine::Behaviour {
        fields {
            pub m_NonSerializedVersion: u32,
        }
        consts {
            kMaxAperture: f32 = 32f32;
            kMaxBladeCount: i32 = 11i32;
            kMinAperture: f32 = 0.7f32;
            kMinBladeCount: i32 = 3i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Camera+CameraCallback")]
            pub CameraCallback = crate::UnityEngine::Camera_CameraCallback;
            #[cfg(feature = "UnityEngine+Camera+GateFitMode")]
            pub GateFitMode = crate::UnityEngine::Camera_GateFitMode;
            #[cfg(feature = "UnityEngine+Camera+GateFitParameters")]
            pub GateFitParameters = crate::UnityEngine::Camera_GateFitParameters;
            #[cfg(feature = "UnityEngine+Camera+MonoOrStereoscopicEye")]
            pub MonoOrStereoscopicEye = crate::UnityEngine::Camera_MonoOrStereoscopicEye;
            #[cfg(feature = "UnityEngine+Camera+ProjectionMatrixMode")]
            pub ProjectionMatrixMode = crate::UnityEngine::Camera_ProjectionMatrixMode;
            #[cfg(feature = "UnityEngine+Camera+RenderRequest")]
            pub RenderRequest = crate::UnityEngine::Camera_RenderRequest;
            #[cfg(feature = "UnityEngine+Camera+RenderRequestMode")]
            pub RenderRequestMode = crate::UnityEngine::Camera_RenderRequestMode;
            #[cfg(feature = "UnityEngine+Camera+RenderRequestOutputSpace")]
            pub RenderRequestOutputSpace = crate::UnityEngine::Camera_RenderRequestOutputSpace;
            #[cfg(feature = "UnityEngine+Camera+SceneViewFilterMode")]
            pub SceneViewFilterMode = crate::UnityEngine::Camera_SceneViewFilterMode;
            #[cfg(feature = "UnityEngine+Camera+StereoscopicEye")]
            pub StereoscopicEye = crate::UnityEngine::Camera_StereoscopicEye;
        }
        methods {
            inst fn AddCommandBuffer(evt: crate::UnityEngine::Rendering::CameraEvent, buffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn AddCommandBufferAsync(evt: crate::UnityEngine::Rendering::CameraEvent, buffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, queueType: crate::UnityEngine::Rendering::ComputeQueueType);
            inst fn AddCommandBufferAsyncImpl(evt: crate::UnityEngine::Rendering::CameraEvent, buffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, queueType: crate::UnityEngine::Rendering::ComputeQueueType);
            static fn AddCommandBufferAsyncImpl_Injected(_unity_self: crate::System::IntPtr, evt: crate::UnityEngine::Rendering::CameraEvent, buffer: crate::System::IntPtr, queueType: crate::UnityEngine::Rendering::ComputeQueueType);
            inst fn AddCommandBufferImpl(evt: crate::UnityEngine::Rendering::CameraEvent, buffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            static fn AddCommandBufferImpl_Injected(_unity_self: crate::System::IntPtr, evt: crate::UnityEngine::Rendering::CameraEvent, buffer: crate::System::IntPtr);
            static fn BumpNonSerializedVersion(cam: __il::Gc<crate::UnityEngine::Camera>);
            inst fn CalculateFrustumCorners(viewport: crate::UnityEngine::Rect, z: f32, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye, outCorners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            inst fn CalculateFrustumCornersInternal(viewport: crate::UnityEngine::Rect, z: f32, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye, outCorners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            static fn CalculateFrustumCornersInternal_Injected(_unity_self: crate::System::IntPtr, viewport: __il::ByRef<crate::UnityEngine::Rect>, z: f32, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye, outCorners: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn CalculateObliqueMatrix(clipPlane: crate::UnityEngine::Vector4) -> crate::UnityEngine::Matrix4x4;
            static fn CalculateObliqueMatrix_Injected(_unity_self: crate::System::IntPtr, clipPlane: __il::ByRef<crate::UnityEngine::Vector4>, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn CalculateProjectionMatrixFromPhysicalProperties(output: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, focalLength: f32, sensorSize: crate::UnityEngine::Vector2, lensShift: crate::UnityEngine::Vector2, nearClip: f32, farClip: f32, gateFitParameters: crate::UnityEngine::Camera_GateFitParameters);
            static fn CalculateProjectionMatrixFromPhysicalPropertiesInternal(output: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, focalLength: f32, sensorSize: crate::UnityEngine::Vector2, lensShift: crate::UnityEngine::Vector2, nearClip: f32, farClip: f32, gateAspect: f32, gateFitMode: crate::UnityEngine::Camera_GateFitMode);
            static fn CalculateProjectionMatrixFromPhysicalPropertiesInternal_Injected(output: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, focalLength: f32, sensorSize: __il::ByRef<crate::UnityEngine::Vector2>, lensShift: __il::ByRef<crate::UnityEngine::Vector2>, nearClip: f32, farClip: f32, gateAspect: f32, gateFitMode: crate::UnityEngine::Camera_GateFitMode);
            inst fn CopyFrom(other: __il::Gc<crate::UnityEngine::Camera>);
            static fn CopyFrom_Injected(_unity_self: crate::System::IntPtr, other: crate::System::IntPtr);
            inst fn CopyStereoDeviceProjectionMatrixToNonJittered(eye: crate::UnityEngine::Camera_StereoscopicEye);
            static fn CopyStereoDeviceProjectionMatrixToNonJittered_Injected(_unity_self: crate::System::IntPtr, eye: crate::UnityEngine::Camera_StereoscopicEye);
            static fn FieldOfViewToFocalLength(fieldOfView: f32, sensorSize: f32) -> f32;
            static fn FireOnPostRender(cam: __il::Gc<crate::UnityEngine::Camera>);
            static fn FireOnPreCull(cam: __il::Gc<crate::UnityEngine::Camera>);
            static fn FireOnPreRender(cam: __il::Gc<crate::UnityEngine::Camera>);
            static fn FocalLengthToFieldOfView(focalLength: f32, sensorSize: f32) -> f32;
            static fn GetAllCameras(cameras: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>) -> i32;
            static fn GetAllCamerasCount() -> i32;
            static fn GetAllCamerasImpl(cam: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>) -> i32;
            static fn GetAllCamerasImpl_Injected(cam: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>) -> i32;
            inst fn GetCameraBufferWarnings() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetCameraBufferWarnings_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn GetCommandBuffers(evt: crate::UnityEngine::Rendering::CameraEvent) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>;
            inst fn GetCommandBuffersImpl(evt: crate::UnityEngine::Rendering::CameraEvent) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>;
            static fn GetCommandBuffersImpl_Injected(_unity_self: crate::System::IntPtr, evt: crate::UnityEngine::Rendering::CameraEvent) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>;
            static fn GetCullingParameters_Internal(camera: __il::Gc<crate::UnityEngine::Camera>, stereoAware: bool, cullingParameters: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>, managedCullingParametersSize: i32) -> bool;
            static fn GetCullingParameters_Internal_Injected(camera: crate::System::IntPtr, stereoAware: bool, cullingParameters: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>, managedCullingParametersSize: i32) -> bool;
            inst fn GetFilterMode() -> i32;
            static fn GetFilterMode_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn GetFrustumPlaneSizeAt(distance: f32) -> crate::UnityEngine::Vector2;
            static fn GetFrustumPlaneSizeAt_Injected(_unity_self: crate::System::IntPtr, distance: f32, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn GetGateFittedFieldOfView() -> f32;
            static fn GetGateFittedFieldOfView_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn GetGateFittedLensShift() -> crate::UnityEngine::Vector2;
            static fn GetGateFittedLensShift_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn GetLayerCullDistances() -> __il::Gc<__il::Il2CppArray<f32>>;
            static fn GetLayerCullDistances_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn GetLocalSpaceAim() -> crate::UnityEngine::Vector3;
            static fn GetLocalSpaceAim_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn GetStereoNonJitteredProjectionMatrix(eye: crate::UnityEngine::Camera_StereoscopicEye) -> crate::UnityEngine::Matrix4x4;
            static fn GetStereoNonJitteredProjectionMatrix_Injected(_unity_self: crate::System::IntPtr, eye: crate::UnityEngine::Camera_StereoscopicEye, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn GetStereoProjectionMatrix(eye: crate::UnityEngine::Camera_StereoscopicEye) -> crate::UnityEngine::Matrix4x4;
            static fn GetStereoProjectionMatrix_Injected(_unity_self: crate::System::IntPtr, eye: crate::UnityEngine::Camera_StereoscopicEye, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn GetStereoViewMatrix(eye: crate::UnityEngine::Camera_StereoscopicEye) -> crate::UnityEngine::Matrix4x4;
            static fn GetStereoViewMatrix_Injected(_unity_self: crate::System::IntPtr, eye: crate::UnityEngine::Camera_StereoscopicEye, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn HorizontalToVerticalFieldOfView(horizontalFieldOfView: f32, aspectRatio: f32) -> f32;
            ctor fn New();
            inst fn OnlyUsedForTesting1();
            inst fn OnlyUsedForTesting2();
            inst fn RemoveAllCommandBuffers();
            inst fn RemoveAllCommandBuffersImpl();
            static fn RemoveAllCommandBuffersImpl_Injected(_unity_self: crate::System::IntPtr);
            inst fn RemoveCommandBuffer(evt: crate::UnityEngine::Rendering::CameraEvent, buffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn RemoveCommandBufferImpl(evt: crate::UnityEngine::Rendering::CameraEvent, buffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            static fn RemoveCommandBufferImpl_Injected(_unity_self: crate::System::IntPtr, evt: crate::UnityEngine::Rendering::CameraEvent, buffer: crate::System::IntPtr);
            inst fn RemoveCommandBuffers(evt: crate::UnityEngine::Rendering::CameraEvent);
            inst fn RemoveCommandBuffersImpl(evt: crate::UnityEngine::Rendering::CameraEvent);
            static fn RemoveCommandBuffersImpl_Injected(_unity_self: crate::System::IntPtr, evt: crate::UnityEngine::Rendering::CameraEvent);
            inst fn Render();
            inst fn RenderDontRestore();
            static fn RenderDontRestore_Injected(_unity_self: crate::System::IntPtr);
            inst fn RenderToCubemapEyeImpl(cubemap: __il::Gc<crate::UnityEngine::RenderTexture>, faceMask: i32, stereoEye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> bool;
            static fn RenderToCubemapEyeImpl_Injected(_unity_self: crate::System::IntPtr, cubemap: crate::System::IntPtr, faceMask: i32, stereoEye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> bool;
            inst fn RenderToCubemapImpl(tex: __il::Gc<crate::UnityEngine::Texture>, faceMask: i32) -> bool;
            static fn RenderToCubemapImpl_Injected(_unity_self: crate::System::IntPtr, tex: crate::System::IntPtr, faceMask: i32) -> bool;
            inst fn RenderToCubemap_Cubemap1(cubemap: __il::Gc<crate::UnityEngine::Cubemap>) -> bool = "RenderToCubemap";
            inst fn RenderToCubemap_Cubemap_i32_0(cubemap: __il::Gc<crate::UnityEngine::Cubemap>, faceMask: i32) -> bool = "RenderToCubemap";
            inst fn RenderToCubemap_RenderTexture3(cubemap: __il::Gc<crate::UnityEngine::RenderTexture>) -> bool = "RenderToCubemap";
            inst fn RenderToCubemap_RenderTexture_i32_2(cubemap: __il::Gc<crate::UnityEngine::RenderTexture>, faceMask: i32) -> bool = "RenderToCubemap";
            inst fn RenderToCubemap_RenderTexture_i32_Camera_MonoOrStereoscopicEye4(cubemap: __il::Gc<crate::UnityEngine::RenderTexture>, faceMask: i32, stereoEye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> bool = "RenderToCubemap";
            inst fn RenderWithShader(shader: __il::Gc<crate::UnityEngine::Shader>, replacementTag: __il::Gc<__il::Il2CppString>);
            static fn RenderWithShader_Injected(_unity_self: crate::System::IntPtr, shader: crate::System::IntPtr, replacementTag: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn Render_Injected(_unity_self: crate::System::IntPtr);
            inst fn Reset();
            inst fn ResetAspect();
            static fn ResetAspect_Injected(_unity_self: crate::System::IntPtr);
            inst fn ResetCullingMatrix();
            static fn ResetCullingMatrix_Injected(_unity_self: crate::System::IntPtr);
            inst fn ResetProjectionMatrix();
            static fn ResetProjectionMatrix_Injected(_unity_self: crate::System::IntPtr);
            inst fn ResetReplacementShader();
            static fn ResetReplacementShader_Injected(_unity_self: crate::System::IntPtr);
            inst fn ResetStereoProjectionMatrices();
            static fn ResetStereoProjectionMatrices_Injected(_unity_self: crate::System::IntPtr);
            inst fn ResetStereoViewMatrices();
            static fn ResetStereoViewMatrices_Injected(_unity_self: crate::System::IntPtr);
            inst fn ResetTransparencySortSettings();
            static fn ResetTransparencySortSettings_Injected(_unity_self: crate::System::IntPtr);
            inst fn ResetWorldToCameraMatrix();
            static fn ResetWorldToCameraMatrix_Injected(_unity_self: crate::System::IntPtr);
            static fn Reset_Injected(_unity_self: crate::System::IntPtr);
            static fn ScreenPointToRay_Injected(_unity_self: crate::System::IntPtr, pos: __il::ByRef<crate::UnityEngine::Vector2>, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye, ret: __il::ByRefMut<crate::UnityEngine::Ray>);
            inst fn ScreenPointToRay_Vector2_Camera_MonoOrStereoscopicEye0(pos: crate::UnityEngine::Vector2, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> crate::UnityEngine::Ray = "ScreenPointToRay";
            inst fn ScreenPointToRay_Vector3_2(pos: crate::UnityEngine::Vector3) -> crate::UnityEngine::Ray = "ScreenPointToRay";
            inst fn ScreenPointToRay_Vector3_Camera_MonoOrStereoscopicEye1(pos: crate::UnityEngine::Vector3, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> crate::UnityEngine::Ray = "ScreenPointToRay";
            inst fn ScreenToViewportPoint(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn ScreenToViewportPoint_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn ScreenToWorldPoint_Camera_MonoOrStereoscopicEye0(position: crate::UnityEngine::Vector3, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> crate::UnityEngine::Vector3 = "ScreenToWorldPoint";
            static fn ScreenToWorldPoint_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn ScreenToWorldPoint_Vector3_1(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "ScreenToWorldPoint";
            inst fn SetLayerCullDistances(d: __il::Gc<__il::Il2CppArray<f32>>);
            static fn SetLayerCullDistances_Injected(_unity_self: crate::System::IntPtr, d: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn SetReplacementShader(shader: __il::Gc<crate::UnityEngine::Shader>, replacementTag: __il::Gc<__il::Il2CppString>);
            static fn SetReplacementShader_Injected(_unity_self: crate::System::IntPtr, shader: crate::System::IntPtr, replacementTag: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn SetStereoProjectionMatrix(eye: crate::UnityEngine::Camera_StereoscopicEye, matrix: crate::UnityEngine::Matrix4x4);
            static fn SetStereoProjectionMatrix_Injected(_unity_self: crate::System::IntPtr, eye: crate::UnityEngine::Camera_StereoscopicEye, matrix: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            inst fn SetStereoViewMatrix(eye: crate::UnityEngine::Camera_StereoscopicEye, matrix: crate::UnityEngine::Matrix4x4);
            static fn SetStereoViewMatrix_Injected(_unity_self: crate::System::IntPtr, eye: crate::UnityEngine::Camera_StereoscopicEye, matrix: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            inst fn SetTargetBuffersImpl(color: crate::UnityEngine::RenderBuffer, depth: crate::UnityEngine::RenderBuffer);
            static fn SetTargetBuffersImpl_Injected(_unity_self: crate::System::IntPtr, color: __il::ByRef<crate::UnityEngine::RenderBuffer>, depth: __il::ByRef<crate::UnityEngine::RenderBuffer>);
            inst fn SetTargetBuffersMRTImpl(color: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RenderBuffer>>, depth: crate::UnityEngine::RenderBuffer);
            static fn SetTargetBuffersMRTImpl_Injected(_unity_self: crate::System::IntPtr, color: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, depth: __il::ByRef<crate::UnityEngine::RenderBuffer>);
            inst fn SetTargetBuffers_Il2CppArray1(colorBuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RenderBuffer>>, depthBuffer: crate::UnityEngine::RenderBuffer) = "SetTargetBuffers";
            inst fn SetTargetBuffers_RenderBuffer0(colorBuffer: crate::UnityEngine::RenderBuffer, depthBuffer: crate::UnityEngine::RenderBuffer) = "SetTargetBuffers";
            static fn SetupCurrent(cur: __il::Gc<crate::UnityEngine::Camera>);
            static fn SetupCurrent_Injected(cur: crate::System::IntPtr);
            inst fn SubmitBuiltInObjectIDRenderRequest(target: __il::Gc<crate::UnityEngine::RenderTexture>, mipLevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            static fn SubmitBuiltInObjectIDRenderRequest_Injected(_unity_self: crate::System::IntPtr, target: crate::System::IntPtr, mipLevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            inst fn SubmitRenderRequest<RequestData>(renderRequest: RequestData);
            inst fn SubmitRenderRequests(renderRequests: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Camera_RenderRequest>>);
            inst fn SubmitRenderRequestsInternal(requests: __il::Gc<__il::Il2CppObject>);
            static fn SubmitRenderRequestsInternal_Injected(_unity_self: crate::System::IntPtr, requests: __il::Gc<__il::Il2CppObject>);
            inst fn TryGetCullingParameters_ByRefMut0(cullingParameters: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>) -> bool = "TryGetCullingParameters";
            inst fn TryGetCullingParameters__cordl_bool_ByRefMut1(stereoAware: bool, cullingParameters: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>) -> bool = "TryGetCullingParameters";
            static fn VerticalToHorizontalFieldOfView(verticalFieldOfView: f32, aspectRatio: f32) -> f32;
            static fn ViewportPointToRay_Injected(_unity_self: crate::System::IntPtr, pos: __il::ByRef<crate::UnityEngine::Vector2>, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye, ret: __il::ByRefMut<crate::UnityEngine::Ray>);
            inst fn ViewportPointToRay_Vector2_Camera_MonoOrStereoscopicEye0(pos: crate::UnityEngine::Vector2, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> crate::UnityEngine::Ray = "ViewportPointToRay";
            inst fn ViewportPointToRay_Vector3_2(pos: crate::UnityEngine::Vector3) -> crate::UnityEngine::Ray = "ViewportPointToRay";
            inst fn ViewportPointToRay_Vector3_Camera_MonoOrStereoscopicEye1(pos: crate::UnityEngine::Vector3, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> crate::UnityEngine::Ray = "ViewportPointToRay";
            inst fn ViewportToScreenPoint(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn ViewportToScreenPoint_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn ViewportToWorldPoint_Camera_MonoOrStereoscopicEye0(position: crate::UnityEngine::Vector3, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> crate::UnityEngine::Vector3 = "ViewportToWorldPoint";
            static fn ViewportToWorldPoint_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn ViewportToWorldPoint_Vector3_1(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "ViewportToWorldPoint";
            inst fn WorldToScreenPoint_Camera_MonoOrStereoscopicEye0(position: crate::UnityEngine::Vector3, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> crate::UnityEngine::Vector3 = "WorldToScreenPoint";
            static fn WorldToScreenPoint_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn WorldToScreenPoint_Vector3_1(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "WorldToScreenPoint";
            inst fn WorldToViewportPoint_Camera_MonoOrStereoscopicEye0(position: crate::UnityEngine::Vector3, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye) -> crate::UnityEngine::Vector3 = "WorldToViewportPoint";
            static fn WorldToViewportPoint_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, eye: crate::UnityEngine::Camera_MonoOrStereoscopicEye, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn WorldToViewportPoint_Vector3_1(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "WorldToViewportPoint";
            inst fn _ctor() = ".ctor";
            static fn get_PreviewCullingLayer() -> i32;
            inst fn get_activeTexture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            static fn get_activeTexture_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_actualRenderingPath() -> crate::UnityEngine::RenderingPath;
            static fn get_actualRenderingPath_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::RenderingPath;
            static fn get_allCameras() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>;
            static fn get_allCamerasCount() -> i32;
            inst fn get_allowDynamicResolution() -> bool;
            static fn get_allowDynamicResolution_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_allowHDR() -> bool;
            static fn get_allowHDR_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_allowMSAA() -> bool;
            static fn get_allowMSAA_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_anamorphism() -> f32;
            static fn get_anamorphism_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_aperture() -> f32;
            static fn get_aperture_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_areVRStereoViewMatricesWithinSingleCullTolerance() -> bool;
            static fn get_areVRStereoViewMatricesWithinSingleCullTolerance_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_aspect() -> f32;
            static fn get_aspect_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_backgroundColor() -> crate::UnityEngine::Color;
            static fn get_backgroundColor_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn get_barrelClipping() -> f32;
            static fn get_barrelClipping_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_bladeCount() -> i32;
            static fn get_bladeCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_cameraToWorldMatrix() -> crate::UnityEngine::Matrix4x4;
            static fn get_cameraToWorldMatrix_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn get_cameraType() -> crate::UnityEngine::CameraType;
            static fn get_cameraType_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::CameraType;
            inst fn get_clearFlags() -> crate::UnityEngine::CameraClearFlags;
            static fn get_clearFlags_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::CameraClearFlags;
            inst fn get_clearStencilAfterLightingPass() -> bool;
            static fn get_clearStencilAfterLightingPass_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_commandBufferCount() -> i32;
            static fn get_commandBufferCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_cullingMask() -> i32;
            static fn get_cullingMask_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_cullingMatrix() -> crate::UnityEngine::Matrix4x4;
            static fn get_cullingMatrix_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn get_current() -> __il::Gc<crate::UnityEngine::Camera>;
            static fn get_currentInternal() -> __il::Gc<crate::UnityEngine::Camera>;
            static fn get_currentInternal_Injected() -> crate::System::IntPtr;
            inst fn get_curvature() -> crate::UnityEngine::Vector2;
            static fn get_curvature_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_depth() -> f32;
            inst fn get_depthTextureMode() -> crate::UnityEngine::DepthTextureMode;
            static fn get_depthTextureMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::DepthTextureMode;
            static fn get_depth_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_eventMask() -> i32;
            static fn get_eventMask_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_farClipPlane() -> f32;
            static fn get_farClipPlane_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_fieldOfView() -> f32;
            static fn get_fieldOfView_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_focalLength() -> f32;
            static fn get_focalLength_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_focusDistance() -> f32;
            static fn get_focusDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_forceIntoRenderTexture() -> bool;
            static fn get_forceIntoRenderTexture_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_gateFit() -> crate::UnityEngine::Camera_GateFitMode;
            static fn get_gateFit_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Camera_GateFitMode;
            inst fn get_iso() -> i32;
            static fn get_iso_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_layerCullDistances() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn get_layerCullSpherical() -> bool;
            inst fn get_layerCullSphericalInternal() -> bool;
            static fn get_layerCullSphericalInternal_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_lensShift() -> crate::UnityEngine::Vector2;
            static fn get_lensShift_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn get_main() -> __il::Gc<crate::UnityEngine::Camera>;
            static fn get_main_Injected() -> crate::System::IntPtr;
            inst fn get_nearClipPlane() -> f32;
            static fn get_nearClipPlane_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_nonJitteredProjectionMatrix() -> crate::UnityEngine::Matrix4x4;
            static fn get_nonJitteredProjectionMatrix_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn get_opaqueSortMode() -> crate::UnityEngine::Rendering::OpaqueSortMode;
            static fn get_opaqueSortMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Rendering::OpaqueSortMode;
            inst fn get_orthographic() -> bool;
            inst fn get_orthographicSize() -> f32;
            static fn get_orthographicSize_Injected(_unity_self: crate::System::IntPtr) -> f32;
            static fn get_orthographic_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_overrideSceneCullingMask() -> u64;
            static fn get_overrideSceneCullingMask_Injected(_unity_self: crate::System::IntPtr) -> u64;
            inst fn get_pixelHeight() -> i32;
            static fn get_pixelHeight_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_pixelRect() -> crate::UnityEngine::Rect;
            static fn get_pixelRect_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Rect>);
            inst fn get_pixelWidth() -> i32;
            static fn get_pixelWidth_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_previousViewProjectionMatrix() -> crate::UnityEngine::Matrix4x4;
            static fn get_previousViewProjectionMatrix_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn get_projectionMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn get_projectionMatrixMode() -> crate::UnityEngine::Camera_ProjectionMatrixMode;
            static fn get_projectionMatrixMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Camera_ProjectionMatrixMode;
            static fn get_projectionMatrix_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn get_rect() -> crate::UnityEngine::Rect;
            static fn get_rect_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Rect>);
            inst fn get_renderCloudsInSceneView() -> bool;
            static fn get_renderCloudsInSceneView_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_renderingPath() -> crate::UnityEngine::RenderingPath;
            static fn get_renderingPath_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::RenderingPath;
            inst fn get_scaledPixelHeight() -> i32;
            static fn get_scaledPixelHeight_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_scaledPixelWidth() -> i32;
            static fn get_scaledPixelWidth_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_scene() -> crate::UnityEngine::SceneManagement::Scene;
            inst fn get_sceneCullingMask() -> u64;
            static fn get_sceneCullingMask_Injected(_unity_self: crate::System::IntPtr) -> u64;
            inst fn get_sceneViewFilterMode() -> crate::UnityEngine::Camera_SceneViewFilterMode;
            static fn get_scene_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::SceneManagement::Scene>);
            inst fn get_sensorSize() -> crate::UnityEngine::Vector2;
            static fn get_sensorSize_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_shutterSpeed() -> f32;
            static fn get_shutterSpeed_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_skyboxMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_skyboxMaterial_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_stereoActiveEye() -> crate::UnityEngine::Camera_MonoOrStereoscopicEye;
            static fn get_stereoActiveEye_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Camera_MonoOrStereoscopicEye;
            inst fn get_stereoConvergence() -> f32;
            static fn get_stereoConvergence_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_stereoEnabled() -> bool;
            static fn get_stereoEnabled_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_stereoSeparation() -> f32;
            static fn get_stereoSeparation_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_stereoTargetEye() -> crate::UnityEngine::StereoTargetEyeMask;
            inst fn get_stereoTargetEyeInternal() -> crate::UnityEngine::StereoTargetEyeMask;
            static fn get_stereoTargetEyeInternal_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::StereoTargetEyeMask;
            inst fn get_targetDisplay() -> i32;
            static fn get_targetDisplay_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_targetTexture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            static fn get_targetTexture_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_transparencySortAxis() -> crate::UnityEngine::Vector3;
            static fn get_transparencySortAxis_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_transparencySortMode() -> crate::UnityEngine::TransparencySortMode;
            static fn get_transparencySortMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::TransparencySortMode;
            inst fn get_useInteractiveLightBakingData() -> bool;
            static fn get_useInteractiveLightBakingData_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_useJitteredProjectionMatrixForTransparentRendering() -> bool;
            static fn get_useJitteredProjectionMatrixForTransparentRendering_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_useOcclusionCulling() -> bool;
            static fn get_useOcclusionCulling_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_usePhysicalProperties() -> bool;
            static fn get_usePhysicalProperties_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_velocity() -> crate::UnityEngine::Vector3;
            static fn get_velocity_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_worldToCameraMatrix() -> crate::UnityEngine::Matrix4x4;
            static fn get_worldToCameraMatrix_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn set_allowDynamicResolution(value: bool);
            static fn set_allowDynamicResolution_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_allowHDR(value: bool);
            static fn set_allowHDR_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_allowMSAA(value: bool);
            static fn set_allowMSAA_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_anamorphism(value: f32);
            static fn set_anamorphism_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_aperture(value: f32);
            static fn set_aperture_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_aspect(value: f32);
            static fn set_aspect_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_backgroundColor(value: crate::UnityEngine::Color);
            static fn set_backgroundColor_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Color>);
            inst fn set_barrelClipping(value: f32);
            static fn set_barrelClipping_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_bladeCount(value: i32);
            static fn set_bladeCount_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_cameraType(value: crate::UnityEngine::CameraType);
            static fn set_cameraType_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::CameraType);
            inst fn set_clearFlags(value: crate::UnityEngine::CameraClearFlags);
            static fn set_clearFlags_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::CameraClearFlags);
            inst fn set_clearStencilAfterLightingPass(value: bool);
            static fn set_clearStencilAfterLightingPass_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_cullingMask(value: i32);
            static fn set_cullingMask_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_cullingMatrix(value: crate::UnityEngine::Matrix4x4);
            static fn set_cullingMatrix_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            inst fn set_curvature(value: crate::UnityEngine::Vector2);
            static fn set_curvature_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_depth(value: f32);
            inst fn set_depthTextureMode(value: crate::UnityEngine::DepthTextureMode);
            static fn set_depthTextureMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::DepthTextureMode);
            static fn set_depth_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_eventMask(value: i32);
            static fn set_eventMask_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_farClipPlane(value: f32);
            static fn set_farClipPlane_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_fieldOfView(value: f32);
            static fn set_fieldOfView_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_focalLength(value: f32);
            static fn set_focalLength_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_focusDistance(value: f32);
            static fn set_focusDistance_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_forceIntoRenderTexture(value: bool);
            static fn set_forceIntoRenderTexture_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_gateFit(value: crate::UnityEngine::Camera_GateFitMode);
            static fn set_gateFit_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Camera_GateFitMode);
            inst fn set_iso(value: i32);
            static fn set_iso_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_layerCullDistances(value: __il::Gc<__il::Il2CppArray<f32>>);
            inst fn set_layerCullSpherical(value: bool);
            inst fn set_layerCullSphericalInternal(value: bool);
            static fn set_layerCullSphericalInternal_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_lensShift(value: crate::UnityEngine::Vector2);
            static fn set_lensShift_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_nearClipPlane(value: f32);
            static fn set_nearClipPlane_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_nonJitteredProjectionMatrix(value: crate::UnityEngine::Matrix4x4);
            static fn set_nonJitteredProjectionMatrix_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            inst fn set_opaqueSortMode(value: crate::UnityEngine::Rendering::OpaqueSortMode);
            static fn set_opaqueSortMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Rendering::OpaqueSortMode);
            inst fn set_orthographic(value: bool);
            inst fn set_orthographicSize(value: f32);
            static fn set_orthographicSize_Injected(_unity_self: crate::System::IntPtr, value: f32);
            static fn set_orthographic_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_overrideSceneCullingMask(value: u64);
            static fn set_overrideSceneCullingMask_Injected(_unity_self: crate::System::IntPtr, value: u64);
            inst fn set_pixelRect(value: crate::UnityEngine::Rect);
            static fn set_pixelRect_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Rect>);
            inst fn set_projectionMatrix(value: crate::UnityEngine::Matrix4x4);
            static fn set_projectionMatrix_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            inst fn set_rect(value: crate::UnityEngine::Rect);
            static fn set_rect_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Rect>);
            inst fn set_renderCloudsInSceneView(value: bool);
            static fn set_renderCloudsInSceneView_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_renderingPath(value: crate::UnityEngine::RenderingPath);
            static fn set_renderingPath_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::RenderingPath);
            inst fn set_scene(value: crate::UnityEngine::SceneManagement::Scene);
            static fn set_scene_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::SceneManagement::Scene>);
            inst fn set_sensorSize(value: crate::UnityEngine::Vector2);
            static fn set_sensorSize_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_shutterSpeed(value: f32);
            static fn set_shutterSpeed_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_stereoConvergence(value: f32);
            static fn set_stereoConvergence_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_stereoSeparation(value: f32);
            static fn set_stereoSeparation_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_stereoTargetEye(value: crate::UnityEngine::StereoTargetEyeMask);
            inst fn set_stereoTargetEyeInternal(value: crate::UnityEngine::StereoTargetEyeMask);
            static fn set_stereoTargetEyeInternal_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::StereoTargetEyeMask);
            inst fn set_targetDisplay(value: i32);
            static fn set_targetDisplay_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_targetTexture(value: __il::Gc<crate::UnityEngine::RenderTexture>);
            static fn set_targetTexture_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_transparencySortAxis(value: crate::UnityEngine::Vector3);
            static fn set_transparencySortAxis_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_transparencySortMode(value: crate::UnityEngine::TransparencySortMode);
            static fn set_transparencySortMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::TransparencySortMode);
            inst fn set_useInteractiveLightBakingData(value: bool);
            static fn set_useInteractiveLightBakingData_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_useJitteredProjectionMatrixForTransparentRendering(value: bool);
            static fn set_useJitteredProjectionMatrixForTransparentRendering_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_useOcclusionCulling(value: bool);
            static fn set_useOcclusionCulling_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_usePhysicalProperties(value: bool);
            static fn set_usePhysicalProperties_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_worldToCameraMatrix(value: crate::UnityEngine::Matrix4x4);
            static fn set_worldToCameraMatrix_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Matrix4x4>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Camera+CameraCallback")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera/CameraCallback", feature = "UnityEngine+Camera+CameraCallback")]
    class Camera_CameraCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(cam: __il::Gc<crate::UnityEngine::Camera>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Camera+GateFitMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera/GateFitMode")]
    enum Camera_GateFitMode: i32 {
        Fill = 3i32,
        Horizontal = 2i32,
        None = 0i32,
        Overscan = 4i32,
        Vertical = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Camera+GateFitParameters")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera/GateFitParameters", feature = "UnityEngine+Camera+GateFitParameters")]
    struct Camera_GateFitParameters {
        fields {
            pub _mode_k__BackingField: crate::UnityEngine::Camera_GateFitMode,
            pub _aspect_k__BackingField: f32,
        }
        methods {
            inst fn get_aspect() -> f32;
            inst fn get_mode() -> crate::UnityEngine::Camera_GateFitMode;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Camera+MonoOrStereoscopicEye")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera/MonoOrStereoscopicEye")]
    enum Camera_MonoOrStereoscopicEye: i32 {
        Left = 0i32,
        Mono = 2i32,
        Right = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Camera+ProjectionMatrixMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera/ProjectionMatrixMode")]
    enum Camera_ProjectionMatrixMode: i32 {
        Explicit = 0i32,
        Implicit = 1i32,
        PhysicalPropertiesBased = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Camera+RenderRequest")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera/RenderRequest", feature = "UnityEngine+Camera+RenderRequest")]
    struct Camera_RenderRequest {
        fields {
            pub m_CameraRenderMode: crate::UnityEngine::Camera_RenderRequestMode,
            pub m_ResultRT: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub m_OutputSpace: crate::UnityEngine::Camera_RenderRequestOutputSpace,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Camera+RenderRequestMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera/RenderRequestMode")]
    enum Camera_RenderRequestMode: i32 {
        BaseColor = 6i32,
        Depth = 2i32,
        DiffuseColor = 13i32,
        Emission = 9i32,
        EntityId = 5i32,
        Metallic = 8i32,
        None = 0i32,
        Normal = 10i32,
        ObjectId = 1i32,
        Occlusion = 12i32,
        Smoothness = 11i32,
        SpecularColor = 7i32,
        VertexNormal = 3i32,
        WorldPosition = 4i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Camera+RenderRequestOutputSpace")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera/RenderRequestOutputSpace")]
    enum Camera_RenderRequestOutputSpace: i32 {
        ScreenSpace = -1i32,
        UV0 = 0i32,
        UV1 = 1i32,
        UV2 = 2i32,
        UV3 = 3i32,
        UV4 = 4i32,
        UV5 = 5i32,
        UV6 = 6i32,
        UV7 = 7i32,
        UV8 = 8i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Camera+SceneViewFilterMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera/SceneViewFilterMode")]
    enum Camera_SceneViewFilterMode: i32 {
        Off = 0i32,
        ShowFiltered = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Camera+StereoscopicEye")]
cordl_type! {
    #[il2cpp("UnityEngine", "Camera/StereoscopicEye")]
    enum Camera_StereoscopicEye: i32 {
        Left = 0i32,
        Right = 1i32,
    }
}
