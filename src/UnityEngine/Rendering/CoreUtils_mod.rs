use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreUtils", feature = "UnityEngine+Rendering+CoreUtils")]
    class CoreUtils: __il::Il2CppObject {
        consts {
            assetCreateMenuPriority1: i32 = 230i32;
            assetCreateMenuPriority2: i32 = 241i32;
            assetCreateMenuPriority3: i32 = 300i32;
            editMenuPriority1: i32 = 320i32;
            editMenuPriority2: i32 = 331i32;
            editMenuPriority3: i32 = 342i32;
            editMenuPriority4: i32 = 353i32;
            gameObjectMenuPriority: i32 = 10i32;
            obsoletePriorityMessage: &'static str = "Use CoreUtils.Priorities instead. #from(2021.2)";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+CoreUtils+Priorities")]
            pub Priorities = crate::UnityEngine::Rendering::CoreUtils_Priorities;
            #[cfg(feature = "UnityEngine+Rendering+CoreUtils+Sections")]
            pub Sections = crate::UnityEngine::Rendering::CoreUtils_Sections;
        }
        methods {
            static fn AreAnimatedMaterialsEnabled(camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            static fn ArePostProcessesEnabled(camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            static fn CalculateViewSpaceCorners(proj: crate::UnityEngine::Matrix4x4, z: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            static fn ClearCubemap(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>, clearColor: crate::UnityEngine::Color, clearMips: bool);
            static fn ClearRenderTarget(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color);
            static fn ConvertLinearToActiveColorSpace(color: crate::UnityEngine::Color) -> crate::UnityEngine::Color;
            static fn ConvertSRGBToActiveColorSpace(color: crate::UnityEngine::Color) -> crate::UnityEngine::Color;
            static fn CreateCubeMesh(min: crate::UnityEngine::Vector3, max: crate::UnityEngine::Vector3) -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn CreateEngineMaterial_Il2CppString0(shaderPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Material> = "CreateEngineMaterial";
            static fn CreateEngineMaterial_Shader1(shader: __il::Gc<crate::UnityEngine::Shader>) -> __il::Gc<crate::UnityEngine::Material> = "CreateEngineMaterial";
            static fn Destroy(obj: __il::Gc<crate::UnityEngine::Object>);
            static fn DivRoundUp(value: i32, divisor: i32) -> i32;
            static fn DrawFullScreen_CommandBuffer_Il2CppArray_MaterialPropertyBlock_i32_5(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, colorBuffers: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, shaderPassId: i32) = "DrawFullScreen";
            static fn DrawFullScreen_CommandBuffer_Il2CppArray_RenderTargetIdentifier_MaterialPropertyBlock_i32_4(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, colorBuffers: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, depthStencilBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, shaderPassId: i32) = "DrawFullScreen";
            static fn DrawFullScreen_CommandBuffer_MaterialPropertyBlock_i32_0(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, shaderPassId: i32) = "DrawFullScreen";
            static fn DrawFullScreen_CommandBuffer_RenderTargetIdentifier_MaterialPropertyBlock_i32_2(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, shaderPassId: i32) = "DrawFullScreen";
            static fn DrawFullScreen_CommandBuffer_RenderTargetIdentifier_RenderTargetIdentifier_MaterialPropertyBlock_i32_3(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, depthStencilBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, shaderPassId: i32) = "DrawFullScreen";
            static fn DrawFullScreen_RasterCommandBuffer_MaterialPropertyBlock_i32_1(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, shaderPassId: i32) = "DrawFullScreen";
            static fn DrawRendererList_CommandBuffer_RendererList1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, rendererList: crate::UnityEngine::Rendering::RendererList) = "DrawRendererList";
            static fn DrawRendererList_IRasterCommandBuffer_RendererList2(cmd: __il::Gc<crate::UnityEngine::Rendering::IRasterCommandBuffer>, rendererList: crate::UnityEngine::Rendering::RendererList) = "DrawRendererList";
            static fn DrawRendererList_ScriptableRenderContext_CommandBuffer_RendererList0(renderContext: crate::UnityEngine::Rendering::ScriptableRenderContext, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, rendererList: crate::UnityEngine::Rendering::RendererList) = "DrawRendererList";
            static fn FixupDepthSlice_CubemapFace1(depthSlice: i32, cubemapFace: crate::UnityEngine::CubemapFace) -> i32 = "FixupDepthSlice";
            static fn FixupDepthSlice_RTHandle0(depthSlice: i32, buffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) -> i32 = "FixupDepthSlice";
            static fn GetAllAssemblyTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            static fn GetAllTypesDerivedFrom<T>() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            static fn GetCorePath() -> __il::Gc<__il::Il2CppString>;
            static fn GetDefaultDepthBufferBits() -> crate::UnityEngine::Rendering::DepthBits;
            static fn GetDefaultDepthOnlyFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetDefaultDepthStencilFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetLastEnumValue<T>() -> T;
            static fn GetMipCount_f32_1(_cordl_size: f32) -> i32 = "GetMipCount";
            static fn GetMipCount_i32_0(_cordl_size: i32) -> i32 = "GetMipCount";
            static fn GetRenderTargetAutoName_GraphicsFormat_Il2CppString__cordl_bool_MSAASamples1(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, name: __il::Gc<__il::Il2CppString>, mips: bool, enableMSAA: bool, msaaSamples: crate::UnityEngine::Rendering::MSAASamples) -> __il::Gc<__il::Il2CppString> = "GetRenderTargetAutoName";
            static fn GetRenderTargetAutoName_GraphicsFormat_TextureDimension_Il2CppString__cordl_bool_MSAASamples__cordl_bool__cordl_bool2(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, dim: crate::UnityEngine::Rendering::TextureDimension, name: __il::Gc<__il::Il2CppString>, mips: bool, enableMSAA: bool, msaaSamples: crate::UnityEngine::Rendering::MSAASamples, dynamicRes: bool, dynamicResExplicit: bool) -> __il::Gc<__il::Il2CppString> = "GetRenderTargetAutoName";
            static fn GetRenderTargetAutoName_Il2CppString_TextureDimension_Il2CppString__cordl_bool_MSAASamples__cordl_bool__cordl_bool3(width: i32, height: i32, depth: i32, format: __il::Gc<__il::Il2CppString>, dim: crate::UnityEngine::Rendering::TextureDimension, name: __il::Gc<__il::Il2CppString>, mips: bool, enableMSAA: bool, msaaSamples: crate::UnityEngine::Rendering::MSAASamples, dynamicRes: bool, dynamicResExplicit: bool) -> __il::Gc<__il::Il2CppString> = "GetRenderTargetAutoName";
            static fn GetRenderTargetAutoName_RenderTextureFormat_Il2CppString__cordl_bool_MSAASamples0(width: i32, height: i32, depth: i32, format: crate::UnityEngine::RenderTextureFormat, name: __il::Gc<__il::Il2CppString>, mips: bool, enableMSAA: bool, msaaSamples: crate::UnityEngine::Rendering::MSAASamples) -> __il::Gc<__il::Il2CppString> = "GetRenderTargetAutoName";
            static fn GetTextureAutoName_GraphicsFormat1(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, dim: crate::UnityEngine::Rendering::TextureDimension, name: __il::Gc<__il::Il2CppString>, mips: bool, depth: i32) -> __il::Gc<__il::Il2CppString> = "GetTextureAutoName";
            static fn GetTextureAutoName_Il2CppString2(width: i32, height: i32, format: __il::Gc<__il::Il2CppString>, dim: crate::UnityEngine::Rendering::TextureDimension, name: __il::Gc<__il::Il2CppString>, mips: bool, depth: i32) -> __il::Gc<__il::Il2CppString> = "GetTextureAutoName";
            static fn GetTextureAutoName_TextureFormat0(width: i32, height: i32, format: crate::UnityEngine::TextureFormat, dim: crate::UnityEngine::Rendering::TextureDimension, name: __il::Gc<__il::Il2CppString>, mips: bool, depth: i32) -> __il::Gc<__il::Il2CppString> = "GetTextureAutoName";
            static fn GetTextureHash(texture: __il::Gc<crate::UnityEngine::Texture>) -> i32;
            static fn HasFlag<T>(mask: T, flag: T) -> bool;
            static fn IsLightOverlapDebugEnabled(camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            static fn IsSceneFilteringEnabled() -> bool;
            static fn IsSceneLightingDisabled(camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            static fn IsSceneViewFogEnabled(camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            static fn IsSceneViewPrefabStageContextHidden() -> bool;
            static fn IsScreenFullyCoveredByCameras(cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>) -> bool;
            static fn PreviousPowerOfTwo(_cordl_size: i32) -> i32;
            static fn SafeRelease_ComputeBuffer1(buffer: __il::Gc<crate::UnityEngine::ComputeBuffer>) = "SafeRelease";
            static fn SafeRelease_GraphicsBuffer0(buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) = "SafeRelease";
            static fn SetKeyword_BaseCommandBuffer_Il2CppString__cordl_bool2(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, keyword: __il::Gc<__il::Il2CppString>, state: bool) = "SetKeyword";
            static fn SetKeyword_CommandBuffer_ComputeShader_Il2CppString__cordl_bool1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cs: __il::Gc<crate::UnityEngine::ComputeShader>, keyword: __il::Gc<__il::Il2CppString>, state: bool) = "SetKeyword";
            static fn SetKeyword_CommandBuffer_Il2CppString__cordl_bool0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, keyword: __il::Gc<__il::Il2CppString>, state: bool) = "SetKeyword";
            static fn SetKeyword_ComputeShader_Il2CppString__cordl_bool5(cs: __il::Gc<crate::UnityEngine::ComputeShader>, keyword: __il::Gc<__il::Il2CppString>, state: bool) = "SetKeyword";
            static fn SetKeyword_Material_Il2CppString__cordl_bool3(material: __il::Gc<crate::UnityEngine::Material>, keyword: __il::Gc<__il::Il2CppString>, state: bool) = "SetKeyword";
            static fn SetKeyword_Material_LocalKeyword__cordl_bool4(material: __il::Gc<crate::UnityEngine::Material>, keyword: crate::UnityEngine::Rendering::LocalKeyword, state: bool) = "SetKeyword";
            static fn SetRenderTarget_CommandBuffer_Il2CppArray_RTHandle25(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffers: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, depthBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_Il2CppArray_RTHandle_ClearFlag26(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffers: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, depthBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, clearFlag: crate::UnityEngine::Rendering::ClearFlag) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_Il2CppArray_RTHandle_ClearFlag_Color27(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffers: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, depthBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_Il2CppArray_RenderTargetIdentifier5(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffers: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, depthBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_Il2CppArray_RenderTargetIdentifier_ClearFlag6(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffers: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, depthBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, clearFlag: crate::UnityEngine::Rendering::ClearFlag) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_Il2CppArray_RenderTargetIdentifier_ClearFlag_Color7(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffers: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, depthBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RTHandle_ClearFlag_Color_i32_CubemapFace_i32_17(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RTHandle_ClearFlag_i32_CubemapFace_i32_19(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, clearFlag: crate::UnityEngine::Rendering::ClearFlag, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RTHandle_RTHandle_ClearFlag_Color_i32_CubemapFace_i32_22(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, depthBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RTHandle_RTHandle_ClearFlag_i32_CubemapFace_i32_21(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, depthBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, clearFlag: crate::UnityEngine::Rendering::ClearFlag, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RTHandle_RTHandle_i32_CubemapFace_i32_20(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, depthBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RTHandle_RenderBufferLoadAction_RenderBufferStoreAction_ClearFlag_Color_i32_CubemapFace_i32_23(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, loadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RTHandle_RenderBufferLoadAction_RenderBufferStoreAction_RTHandle_RenderBufferLoadAction_RenderBufferStoreAction_ClearFlag_Color_i32_CubemapFace_i32_24(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, colorLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, colorStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, depthBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, depthLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, depthStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_ClearFlag_Color_i32_CubemapFace_i32_0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_ClearFlag_i32_CubemapFace_i32_1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, clearFlag: crate::UnityEngine::Rendering::ClearFlag, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_ClearFlag11(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, loadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, clearFlag: crate::UnityEngine::Rendering::ClearFlag) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_ClearFlag_Color8(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, loadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_ClearFlag_Color_i32_CubemapFace_i32_10(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, loadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_RenderBufferLoadAction_RenderBufferStoreAction_ClearFlag_Color15(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, colorLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, colorStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, depthLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, depthStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_ClearFlag16(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, colorLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, colorStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, depthBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, depthLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, depthStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, clearFlag: crate::UnityEngine::Rendering::ClearFlag) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_ClearFlag_Color12(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, colorLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, colorStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, depthBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, depthLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, depthStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_ClearFlag_Color_i32_CubemapFace_i32_14(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, colorLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, colorStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, depthBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, depthLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, depthStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_i32_CubemapFace_i32_13(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, colorLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, colorStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, depthBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, depthLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, depthStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_i32_CubemapFace_i32_9(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, loadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderTargetIdentifier_ClearFlag_Color_i32_CubemapFace_i32_4(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, depthBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderTargetIdentifier_ClearFlag_i32_CubemapFace_i32_3(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, depthBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, clearFlag: crate::UnityEngine::Rendering::ClearFlag, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_CommandBuffer_RenderTargetIdentifier_RenderTargetIdentifier_i32_CubemapFace_i32_2(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, colorBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, depthBuffer: crate::UnityEngine::Rendering::RenderTargetIdentifier, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetRenderTarget_ComputeCommandBuffer_RTHandle_ClearFlag_Color_i32_CubemapFace_i32_18(cmd: __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>, buffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color, miplevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            static fn SetShadingRateCombiner(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, stage: crate::UnityEngine::Rendering::ShadingRateCombinerStage, combiner: crate::UnityEngine::Rendering::ShadingRateCombiner);
            static fn SetShadingRateFragmentSize(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, baseShadingRateFragmentSize: crate::UnityEngine::Rendering::ShadingRateFragmentSize);
            static fn SetShadingRateImage(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, shadingRateImage: __il::ByRef<crate::UnityEngine::Rendering::RenderTargetIdentifier>);
            static fn SetViewport(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, target: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            static fn SetViewportAndClear(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color);
            static fn Swap<T>(a: __il::ByRefMut<T>, b: __il::ByRefMut<T>);
            static fn get_blackCubeTexture() -> __il::Gc<crate::UnityEngine::Cubemap>;
            static fn get_blackVolumeTexture() -> __il::Gc<crate::UnityEngine::Texture3D>;
            static fn get_emptyBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            static fn get_emptyUAV() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            static fn get_magentaCubeTexture() -> __il::Gc<crate::UnityEngine::Cubemap>;
            static fn get_magentaCubeTextureArray() -> __il::Gc<crate::UnityEngine::CubemapArray>;
            static fn get_whiteCubeTexture() -> __il::Gc<crate::UnityEngine::Cubemap>;
            static fn get_whiteVolumeTexture() -> __il::Gc<crate::UnityEngine::Texture3D>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreUtils+Priorities")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreUtils/Priorities", feature = "UnityEngine+Rendering+CoreUtils+Priorities")]
    class CoreUtils_Priorities: __il::Il2CppObject {
        consts {
            assetsCreateRenderingMenuPriority: i32 = 308i32;
            assetsCreateShaderMenuPriority: i32 = 83i32;
            editMenuPriority: i32 = 320i32;
            gameObjectMenuPriority: i32 = 10i32;
            scriptingPriority: i32 = 40i32;
            srpLensFlareMenuPriority: i32 = 9i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreUtils+Sections")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreUtils/Sections", feature = "UnityEngine+Rendering+CoreUtils+Sections")]
    class CoreUtils_Sections: __il::Il2CppObject {
        consts {
            section1: i32 = 10000i32;
            section2: i32 = 20000i32;
            section3: i32 = 30000i32;
            section4: i32 = 40000i32;
            section5: i32 = 50000i32;
            section6: i32 = 60000i32;
            section7: i32 = 70000i32;
            section8: i32 = 80000i32;
        }
    }
}
