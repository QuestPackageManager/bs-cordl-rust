use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LensFlareCommonSRP")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LensFlareCommonSRP", feature = "UnityEngine+Rendering+LensFlareCommonSRP")]
    class LensFlareCommonSRP: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+LensFlareCommonSRP+LensFlareCompInfo")]
            pub LensFlareCompInfo = crate::UnityEngine::Rendering::LensFlareCommonSRP_LensFlareCompInfo;
        }
        methods {
            inst fn AddData(newData: __il::Gc<crate::UnityEngine::Rendering::LensFlareComponentSRP>);
            static fn CalcCropExtents(actualWidth: f32, actualHeight: f32, fieldOfView: f32, d: f32) -> crate::UnityEngine::Vector2;
            static fn CalcViewExtents(actualWidth: f32, actualHeight: f32, fieldOfView: f32) -> crate::UnityEngine::Vector2;
            static fn CheckOcclusionBasedOnDeviceType() -> bool;
            static fn ComputeOcclusion_CommandBuffer1(lensFlareShader: __il::Gc<crate::UnityEngine::Material>, cam: __il::Gc<crate::UnityEngine::Camera>, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, xrIndex: i32, actualWidth: f32, actualHeight: f32, usePanini: bool, paniniDistance: f32, paniniCropToFit: f32, isCameraRelative: bool, cameraPositionWS: crate::UnityEngine::Vector3, viewProjMatrix: crate::UnityEngine::Matrix4x4, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, taaEnabled: bool, hasCloudLayer: bool, cloudOpacityTexture: __il::Gc<crate::UnityEngine::Texture>, sunOcclusionTexture: __il::Gc<crate::UnityEngine::Texture>) = "ComputeOcclusion";
            static fn ComputeOcclusion_UnsafeCommandBuffer0(lensFlareShader: __il::Gc<crate::UnityEngine::Material>, cam: __il::Gc<crate::UnityEngine::Camera>, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, xrIndex: i32, actualWidth: f32, actualHeight: f32, usePanini: bool, paniniDistance: f32, paniniCropToFit: f32, isCameraRelative: bool, cameraPositionWS: crate::UnityEngine::Vector3, viewProjMatrix: crate::UnityEngine::Matrix4x4, cmd: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>, taaEnabled: bool, hasCloudLayer: bool, cloudOpacityTexture: __il::Gc<crate::UnityEngine::Texture>, sunOcclusionTexture: __il::Gc<crate::UnityEngine::Texture>) = "ComputeOcclusion";
            static fn Dispose();
            static fn DoComponent(occlusionOnly: bool, info: __il::Gc<crate::UnityEngine::Rendering::LensFlareCommonSRP_LensFlareCompInfo>, cam: __il::Gc<crate::UnityEngine::Camera>, cameraPositionWS: crate::UnityEngine::Vector3, actualWidth: f32, actualHeight: f32, usePanini: bool, paniniDistance: f32, paniniCropToFit: f32, isCameraRelative: bool, viewProjMatrix: crate::UnityEngine::Matrix4x4, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, flarePosWS: __il::ByRefMut<crate::UnityEngine::Vector3>, flarePosViewport: __il::ByRefMut<crate::UnityEngine::Vector3>, flarePosScreen: __il::ByRefMut<crate::UnityEngine::Vector2>, camToFlare: __il::ByRefMut<crate::UnityEngine::Vector3>, light: __il::ByRefMut<__il::Gc<crate::UnityEngine::Light>>, isDirLight: __il::ByRefMut<bool>, flareIntensity: __il::ByRefMut<f32>, distanceAttenuation: __il::ByRefMut<f32>) -> bool;
            static fn DoLensFlareDataDrivenCommon_CommandBuffer1(lensFlareShader: __il::Gc<crate::UnityEngine::Material>, cam: __il::Gc<crate::UnityEngine::Camera>, viewport: crate::UnityEngine::Rect, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, xrIndex: i32, actualWidth: f32, actualHeight: f32, usePanini: bool, paniniDistance: f32, paniniCropToFit: f32, isCameraRelative: bool, cameraPositionWS: crate::UnityEngine::Vector3, viewProjMatrix: crate::UnityEngine::Matrix4x4, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, taaEnabled: bool, hasCloudLayer: bool, cloudOpacityTexture: __il::Gc<crate::UnityEngine::Texture>, sunOcclusionTexture: __il::Gc<crate::UnityEngine::Texture>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, GetLensFlareLightAttenuation: __il::Gc<crate::System::Func_4<__il::Gc<crate::UnityEngine::Light>, __il::Gc<crate::UnityEngine::Camera>, crate::UnityEngine::Vector3, f32>>, debugView: bool) = "DoLensFlareDataDrivenCommon";
            static fn DoLensFlareDataDrivenCommon_UnsafeCommandBuffer0(lensFlareShader: __il::Gc<crate::UnityEngine::Material>, cam: __il::Gc<crate::UnityEngine::Camera>, viewport: crate::UnityEngine::Rect, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, xrIndex: i32, actualWidth: f32, actualHeight: f32, usePanini: bool, paniniDistance: f32, paniniCropToFit: f32, isCameraRelative: bool, cameraPositionWS: crate::UnityEngine::Vector3, viewProjMatrix: crate::UnityEngine::Matrix4x4, cmd: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>, taaEnabled: bool, hasCloudLayer: bool, cloudOpacityTexture: __il::Gc<crate::UnityEngine::Texture>, sunOcclusionTexture: __il::Gc<crate::UnityEngine::Texture>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, GetLensFlareLightAttenuation: __il::Gc<crate::System::Func_4<__il::Gc<crate::UnityEngine::Light>, __il::Gc<crate::UnityEngine::Camera>, crate::UnityEngine::Vector3, f32>>, debugView: bool) = "DoLensFlareDataDrivenCommon";
            static fn DoLensFlareScreenSpaceCommon_CommandBuffer1(lensFlareShader: __il::Gc<crate::UnityEngine::Material>, cam: __il::Gc<crate::UnityEngine::Camera>, actualWidth: f32, actualHeight: f32, tintColor: crate::UnityEngine::Color, originalBloomTexture: __il::Gc<crate::UnityEngine::Texture>, bloomMipTexture: __il::Gc<crate::UnityEngine::Texture>, spectralLut: __il::Gc<crate::UnityEngine::Texture>, streakTextureTmp: __il::Gc<crate::UnityEngine::Texture>, streakTextureTmp2: __il::Gc<crate::UnityEngine::Texture>, parameters1: crate::UnityEngine::Vector4, parameters2: crate::UnityEngine::Vector4, parameters3: crate::UnityEngine::Vector4, parameters4: crate::UnityEngine::Vector4, parameters5: crate::UnityEngine::Vector4, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, result: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, debugView: bool) = "DoLensFlareScreenSpaceCommon";
            static fn DoLensFlareScreenSpaceCommon_UnsafeCommandBuffer0(lensFlareShader: __il::Gc<crate::UnityEngine::Material>, cam: __il::Gc<crate::UnityEngine::Camera>, actualWidth: f32, actualHeight: f32, tintColor: crate::UnityEngine::Color, originalBloomTexture: __il::Gc<crate::UnityEngine::Texture>, bloomMipTexture: __il::Gc<crate::UnityEngine::Texture>, spectralLut: __il::Gc<crate::UnityEngine::Texture>, streakTextureTmp: __il::Gc<crate::UnityEngine::Texture>, streakTextureTmp2: __il::Gc<crate::UnityEngine::Texture>, parameters1: crate::UnityEngine::Vector4, parameters2: crate::UnityEngine::Vector4, parameters3: crate::UnityEngine::Vector4, parameters4: crate::UnityEngine::Vector4, parameters5: crate::UnityEngine::Vector4, cmd: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>, result: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, debugView: bool) = "DoLensFlareScreenSpaceCommon";
            static fn DoPaniniProjection(screenPos: crate::UnityEngine::Vector2, actualWidth: f32, actualHeight: f32, fieldOfView: f32, paniniProjectionCropToFit: f32, paniniProjectionDistance: f32) -> crate::UnityEngine::Vector2;
            static fn ForceSingleElement(element: __il::Gc<crate::UnityEngine::Rendering::LensFlareDataElementSRP>) -> bool;
            static fn GetFlareData0(screenPos: crate::UnityEngine::Vector2, translationScale: crate::UnityEngine::Vector2, rayOff0: crate::UnityEngine::Vector2, vLocalScreenRatio: crate::UnityEngine::Vector2, angleDeg: f32, position: f32, angularOffset: f32, positionOffset: crate::UnityEngine::Vector2, autoRotate: bool) -> crate::UnityEngine::Vector4;
            static fn GetLensFlareRayOffset(screenPos: crate::UnityEngine::Vector2, position: f32, globalCos0: f32, globalSin0: f32) -> crate::UnityEngine::Vector2;
            inst fn GetNextAvailableIndex() -> i32;
            static fn GetOcclusionRTFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn Initialize();
            static fn InternalGetFlareData0(screenPos: crate::UnityEngine::Vector2, translationScale: crate::UnityEngine::Vector2, rayOff0: crate::UnityEngine::Vector2, vLocalScreenRatio: crate::UnityEngine::Vector2, angleDeg: f32, position: f32, angularOffset: f32, positionOffset: crate::UnityEngine::Vector2, autoRotate: bool) -> crate::UnityEngine::Vector4;
            static fn IsCloudLayerOpacityNeeded(cam: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            inst fn IsEmpty() -> bool;
            static fn IsLensFlareSRPHidden(cam: __il::Gc<crate::UnityEngine::Camera>, comp: __il::Gc<crate::UnityEngine::Rendering::LensFlareComponentSRP>, data: __il::Gc<crate::UnityEngine::Rendering::LensFlareDataSRP>) -> bool;
            static fn IsOcclusionRTCompatible() -> bool;
            ctor fn New();
            static fn Panini_Generic_Inv(projPos: crate::UnityEngine::Vector2, d: f32) -> crate::UnityEngine::Vector2;
            static fn PreDrawSetup(occlusionOnly: bool, clearRenderTarget: bool, rt: crate::UnityEngine::Rendering::RenderTargetIdentifier, cam: __il::Gc<crate::UnityEngine::Camera>, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, xrIndex: i32, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) -> bool;
            static fn ProcessLensFlareSRPElements(elements: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::LensFlareDataElementSRP>>>>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, globalColorModulation: crate::UnityEngine::Color, light: __il::Gc<crate::UnityEngine::Light>, compIntensity: f32, scale: f32, lensFlareShader: __il::Gc<crate::UnityEngine::Material>, screenPos: crate::UnityEngine::Vector2, compAllowOffScreen: bool, aspect: f32, flareData6: crate::UnityEngine::Vector4, preview: bool, depth: i32);
            static fn ProcessLensFlareSRPElementsSingle(element: __il::Gc<crate::UnityEngine::Rendering::LensFlareDataElementSRP>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, globalColorModulation: crate::UnityEngine::Color, light: __il::Gc<crate::UnityEngine::Light>, compIntensity: f32, scale: f32, lensFlareShader: __il::Gc<crate::UnityEngine::Material>, screenPos: crate::UnityEngine::Vector2, compAllowOffScreen: bool, vScreenRatio: crate::UnityEngine::Vector2, flareData1: crate::UnityEngine::Vector3, preview: bool, depth: i32);
            inst fn RemoveData(data: __il::Gc<crate::UnityEngine::Rendering::LensFlareComponentSRP>);
            static fn ShapeAttenuateForwardLight(forward: crate::UnityEngine::Vector3, wo: crate::UnityEngine::Vector3) -> f32;
            static fn ShapeAttenuationAreaDiscLight(forward: crate::UnityEngine::Vector3, wo: crate::UnityEngine::Vector3) -> f32;
            static fn ShapeAttenuationAreaRectangleLight(forward: crate::UnityEngine::Vector3, wo: crate::UnityEngine::Vector3) -> f32;
            static fn ShapeAttenuationAreaTubeLight(lightPositionWS: crate::UnityEngine::Vector3, lightSide: crate::UnityEngine::Vector3, lightWidth: f32, cam: __il::Gc<crate::UnityEngine::Camera>) -> f32;
            static fn ShapeAttenuationDirLight(forward: crate::UnityEngine::Vector3, wo: crate::UnityEngine::Vector3) -> f32;
            static fn ShapeAttenuationPointLight() -> f32;
            static fn ShapeAttenuationSpotBoxLight(forward: crate::UnityEngine::Vector3, wo: crate::UnityEngine::Vector3) -> f32;
            static fn ShapeAttenuationSpotConeLight(forward: crate::UnityEngine::Vector3, wo: crate::UnityEngine::Vector3, spotAngle: f32, innerSpotPercent01: f32) -> f32;
            static fn ShapeAttenuationSpotPyramidLight(forward: crate::UnityEngine::Vector3, wo: crate::UnityEngine::Vector3) -> f32;
            static fn WorldToViewport(camera: __il::Gc<crate::UnityEngine::Camera>, isLocalLight: bool, isCameraRelative: bool, viewProjMatrix: crate::UnityEngine::Matrix4x4, positionWS: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn WorldToViewportDistance(cam: __il::Gc<crate::UnityEngine::Camera>, positionWS: crate::UnityEngine::Vector3, isPerspective: bool) -> crate::UnityEngine::Vector3;
            static fn WorldToViewportLocal(isCameraRelative: bool, viewProjMatrix: crate::UnityEngine::Matrix4x4, cameraPosWS: crate::UnityEngine::Vector3, positionWS: crate::UnityEngine::Vector3, isPerspective: bool) -> crate::UnityEngine::Vector3;
            static fn _ProcessLensFlareSRPElementsSingle_g__ComputeLocalSize_80_0(rayOff: crate::UnityEngine::Vector2, rayOff0: crate::UnityEngine::Vector2, curSize: crate::UnityEngine::Vector2, distortionCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, arg4: __il::ByRefMut<__il::ValueTypePadding<40>>) -> crate::UnityEngine::Vector2 = "<ProcessLensFlareSRPElementsSingle>g__ComputeLocalSize|80_0";
            static fn _ProcessLensFlareSRPElementsSingle_g__RandomRange_80_1(min: f32, max: f32) -> f32 = "<ProcessLensFlareSRPElementsSingle>g__RandomRange|80_1";
            static fn _ShapeAttenuationAreaTubeLight_g__DiffLineIntegral_63_2(p1: crate::UnityEngine::Vector3, p2: crate::UnityEngine::Vector3) -> f32 = "<ShapeAttenuationAreaTubeLight>g__DiffLineIntegral|63_2";
            static fn _ShapeAttenuationAreaTubeLight_g__Fpo_63_0(d: f32, l: f32) -> f32 = "<ShapeAttenuationAreaTubeLight>g__Fpo|63_0";
            static fn _ShapeAttenuationAreaTubeLight_g__Fwt_63_1(d: f32, l: f32) -> f32 = "<ShapeAttenuationAreaTubeLight>g__Fwt|63_1";
            inst fn _ctor() = ".ctor";
            inst fn get_Data() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::LensFlareCommonSRP_LensFlareCompInfo>>>;
            static fn get_Instance() -> __il::Gc<crate::UnityEngine::Rendering::LensFlareCommonSRP>;
            static fn get_requireOcclusionRTRandomWrite() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LensFlareCommonSRP+LensFlareCompInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LensFlareCommonSRP/LensFlareCompInfo", feature = "UnityEngine+Rendering+LensFlareCommonSRP+LensFlareCompInfo")]
    class LensFlareCommonSRP_LensFlareCompInfo: __il::Il2CppObject {
        fields {
            pub index: i32,
            pub comp: __il::Gc<crate::UnityEngine::Rendering::LensFlareComponentSRP>,
        }
        methods {
            ctor fn New(idx: i32, cmp: __il::Gc<crate::UnityEngine::Rendering::LensFlareComponentSRP>);
            inst fn _ctor(idx: i32, cmp: __il::Gc<crate::UnityEngine::Rendering::LensFlareComponentSRP>) = ".ctor";
        }
    }
}
