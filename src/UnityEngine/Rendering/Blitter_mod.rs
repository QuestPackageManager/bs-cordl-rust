use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Blitter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Blitter", feature = "UnityEngine+Rendering+Blitter")]
    class Blitter: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Blitter+BlitColorAndDepthPassNames")]
            pub BlitColorAndDepthPassNames = crate::UnityEngine::Rendering::Blitter_BlitColorAndDepthPassNames;
            #[cfg(feature = "UnityEngine+Rendering+Blitter+BlitShaderIDs")]
            pub BlitShaderIDs = crate::UnityEngine::Rendering::Blitter_BlitShaderIDs;
            #[cfg(feature = "UnityEngine+Rendering+Blitter+BlitShaderPassNames")]
            pub BlitShaderPassNames = crate::UnityEngine::Rendering::Blitter_BlitShaderPassNames;
        }
        methods {
            static fn BlitCameraTexture2D(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, mipLevel: f32, bilinear: bool);
            static fn BlitCameraTexture_Material_i32_1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitCameraTexture";
            static fn BlitCameraTexture_Rect_f32__cordl_bool5(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destViewport: crate::UnityEngine::Rect, mipLevel: f32, bilinear: bool) = "BlitCameraTexture";
            static fn BlitCameraTexture_RenderBufferLoadAction_RenderBufferStoreAction_Material_i32_3(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, loadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitCameraTexture";
            static fn BlitCameraTexture_Vector4_RenderBufferLoadAction_RenderBufferStoreAction_Material_i32_2(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, loadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitCameraTexture";
            static fn BlitCameraTexture_Vector4_f32__cordl_bool4(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, mipLevel: f32, bilinear: bool) = "BlitCameraTexture";
            static fn BlitCameraTexture_f32__cordl_bool0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, mipLevel: f32, bilinear: bool) = "BlitCameraTexture";
            static fn BlitColorAndDepth_CommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, sourceColor: __il::Gc<crate::UnityEngine::Texture>, sourceDepth: __il::Gc<crate::UnityEngine::RenderTexture>, scaleBias: crate::UnityEngine::Vector4, mipLevel: f32, blitDepth: bool) = "BlitColorAndDepth";
            static fn BlitColorAndDepth_RasterCommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, sourceColor: __il::Gc<crate::UnityEngine::Texture>, sourceDepth: __il::Gc<crate::UnityEngine::RenderTexture>, scaleBias: crate::UnityEngine::Vector4, mipLevel: f32, blitDepth: bool) = "BlitColorAndDepth";
            static fn BlitCubeToOctahedral2DQuad(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Texture>, scaleBiasRT: crate::UnityEngine::Vector4, mipLevelTex: i32);
            static fn BlitCubeToOctahedral2DQuadSingleChannel(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Texture>, scaleBiasRT: crate::UnityEngine::Vector4, mipLevelTex: i32);
            static fn BlitCubeToOctahedral2DQuadWithPadding(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Texture>, textureSize: crate::UnityEngine::Vector2, scaleBiasRT: crate::UnityEngine::Vector4, mipLevelTex: i32, bilinear: bool, paddingInPixels: i32, decodeInstructions: crate::System::Nullable_1<crate::UnityEngine::Vector4>);
            static fn BlitDepth(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, sourceDepth: __il::Gc<crate::UnityEngine::RenderTexture>, scaleBias: crate::UnityEngine::Vector4, mipLevel: f32);
            static fn BlitOctahedralWithPadding(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Texture>, textureSize: crate::UnityEngine::Vector2, scaleBiasTex: crate::UnityEngine::Vector4, scaleBiasRT: crate::UnityEngine::Vector4, mipLevelTex: i32, bilinear: bool, paddingInPixels: i32);
            static fn BlitOctahedralWithPaddingMultiply(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Texture>, textureSize: crate::UnityEngine::Vector2, scaleBiasTex: crate::UnityEngine::Vector4, scaleBiasRT: crate::UnityEngine::Vector4, mipLevelTex: i32, bilinear: bool, paddingInPixels: i32);
            static fn BlitQuad(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Texture>, scaleBiasTex: crate::UnityEngine::Vector4, scaleBiasRT: crate::UnityEngine::Vector4, mipLevelTex: i32, bilinear: bool);
            static fn BlitQuadSingleChannel(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Texture>, scaleBiasTex: crate::UnityEngine::Vector4, scaleBiasRT: crate::UnityEngine::Vector4, mipLevelTex: i32);
            static fn BlitQuadWithPadding(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Texture>, textureSize: crate::UnityEngine::Vector2, scaleBiasTex: crate::UnityEngine::Vector4, scaleBiasRT: crate::UnityEngine::Vector4, mipLevelTex: i32, bilinear: bool, paddingInPixels: i32);
            static fn BlitQuadWithPaddingMultiply(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Texture>, textureSize: crate::UnityEngine::Vector2, scaleBiasTex: crate::UnityEngine::Vector4, scaleBiasRT: crate::UnityEngine::Vector4, mipLevelTex: i32, bilinear: bool, paddingInPixels: i32);
            static fn BlitTexture2D_CommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, mipLevel: f32, bilinear: bool) = "BlitTexture2D";
            static fn BlitTexture2D_RasterCommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, mipLevel: f32, bilinear: bool) = "BlitTexture2D";
            static fn BlitTexture_CommandBuffer_RTHandle_Vector4_Material_i32_6(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitTexture";
            static fn BlitTexture_CommandBuffer_RTHandle_Vector4_Material_i32_f32_i32_1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, material: __il::Gc<crate::UnityEngine::Material>, pass: i32, sourceMipLevel: f32, sourceDepthSlice: i32) = "BlitTexture";
            static fn BlitTexture_CommandBuffer_RTHandle_Vector4_f32__cordl_bool3(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, mipLevel: f32, bilinear: bool) = "BlitTexture";
            static fn BlitTexture_CommandBuffer_RTHandle_Vector4_f32_i32__cordl_bool0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, sourceMipLevel: f32, sourceDepthSlice: i32, bilinear: bool) = "BlitTexture";
            static fn BlitTexture_CommandBuffer_RenderTargetIdentifier_RenderTargetIdentifier_Material_i32_9(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: crate::UnityEngine::Rendering::RenderTargetIdentifier, destination: crate::UnityEngine::Rendering::RenderTargetIdentifier, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitTexture";
            static fn BlitTexture_CommandBuffer_RenderTargetIdentifier_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_Material_i32_10(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: crate::UnityEngine::Rendering::RenderTargetIdentifier, destination: crate::UnityEngine::Rendering::RenderTargetIdentifier, loadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitTexture";
            static fn BlitTexture_CommandBuffer_RenderTargetIdentifier_Vector4_Material_i32_8(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: crate::UnityEngine::Rendering::RenderTargetIdentifier, scaleBias: crate::UnityEngine::Vector4, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitTexture";
            static fn BlitTexture_CommandBuffer_Vector4_Material_i32_11(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleBias: crate::UnityEngine::Vector4, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitTexture";
            static fn BlitTexture_RasterCommandBuffer_RTHandle_Vector4_Material_i32_4(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitTexture";
            static fn BlitTexture_RasterCommandBuffer_RTHandle_Vector4_f32__cordl_bool2(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, mipLevel: f32, bilinear: bool) = "BlitTexture";
            static fn BlitTexture_RasterCommandBuffer_RenderTargetIdentifier_Vector4_Material_i32_7(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, source: crate::UnityEngine::Rendering::RenderTargetIdentifier, scaleBias: crate::UnityEngine::Vector4, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitTexture";
            static fn BlitTexture_RasterCommandBuffer_Vector4_Material_i32_12(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, scaleBias: crate::UnityEngine::Vector4, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitTexture";
            static fn BlitTexture_UnsafeCommandBuffer_RTHandle_Vector4_Material_i32_5(cmd: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, scaleBias: crate::UnityEngine::Vector4, material: __il::Gc<crate::UnityEngine::Material>, pass: i32) = "BlitTexture";
            static fn CanCopyMSAA_0() -> bool = "CanCopyMSAA";
            static fn CanCopyMSAA__cordl_bool1(srcBindTextureMS: bool) -> bool = "CanCopyMSAA";
            static fn Cleanup();
            static fn CopyTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, isMSAA: bool, force2DForXR: bool);
            static fn DrawQuadMesh(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32, propertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>);
            static fn DrawQuad_CommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32) = "DrawQuad";
            static fn DrawQuad_CommandBuffer_MaterialPropertyBlock2(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32, propertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>) = "DrawQuad";
            static fn DrawQuad_RasterCommandBuffer_MaterialPropertyBlock0(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32, propertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>) = "DrawQuad";
            static fn DrawTriangle_CommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32) = "DrawTriangle";
            static fn DrawTriangle_CommandBuffer_MaterialPropertyBlock2(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32, propertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>) = "DrawTriangle";
            static fn DrawTriangle_RasterCommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32) = "DrawTriangle";
            static fn GetBlitMaterial(dimension: crate::UnityEngine::Rendering::TextureDimension, singleSlice: bool) -> __il::Gc<crate::UnityEngine::Material>;
            static fn Initialize(blitPS: __il::Gc<crate::UnityEngine::Shader>, blitColorAndDepthPS: __il::Gc<crate::UnityEngine::Shader>);
            static fn _Initialize_g__GetFullScreenTriangleTexCoord_17_1() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>> = "<Initialize>g__GetFullScreenTriangleTexCoord|17_1";
            static fn _Initialize_g__GetFullScreenTriangleVertexPosition_17_0(z: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>> = "<Initialize>g__GetFullScreenTriangleVertexPosition|17_0";
            static fn _Initialize_g__GetQuadTexCoord_17_3() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>> = "<Initialize>g__GetQuadTexCoord|17_3";
            static fn _Initialize_g__GetQuadVertexPosition_17_2(z: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>> = "<Initialize>g__GetQuadVertexPosition|17_2";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Blitter+BlitColorAndDepthPassNames")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Blitter/BlitColorAndDepthPassNames")]
    enum Blitter_BlitColorAndDepthPassNames: i32 {
        ColorAndDepth = 1i32,
        ColorOnly = 0i32,
        DepthOnly = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Blitter+BlitShaderIDs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Blitter/BlitShaderIDs", feature = "UnityEngine+Rendering+Blitter+BlitShaderIDs")]
    class Blitter_BlitShaderIDs: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Blitter+BlitShaderPassNames")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Blitter/BlitShaderPassNames")]
    enum Blitter_BlitShaderPassNames: i32 {
        Bilinear = 1i32,
        BilinearCubeToOctahedralPadding = 22i32,
        BilinearQuad = 3i32,
        BilinearQuadAlpha = 19i32,
        BilinearQuadLuminance = 18i32,
        BilinearQuadPadding = 5i32,
        BilinearQuadPaddingAlphaBlend = 10i32,
        BilinearQuadPaddingAlphaBlendOctahedral = 13i32,
        BilinearQuadPaddingAlphaBlendRepeat = 12i32,
        BilinearQuadPaddingOctahedral = 8i32,
        BilinearQuadPaddingRepeat = 7i32,
        BilinearQuadRed = 20i32,
        CubeToOctahedral = 14i32,
        CubeToOctahedralAlpha = 16i32,
        CubeToOctahedralLuminance = 15i32,
        CubeToOctahedralRed = 17i32,
        Nearest = 0i32,
        NearestCubeToOctahedralPadding = 21i32,
        NearestQuad = 2i32,
        NearestQuadPadding = 4i32,
        NearestQuadPaddingAlphaBlend = 9i32,
        NearestQuadPaddingAlphaBlendRepeat = 11i32,
        NearestQuadPaddingRepeat = 6i32,
    }
}
