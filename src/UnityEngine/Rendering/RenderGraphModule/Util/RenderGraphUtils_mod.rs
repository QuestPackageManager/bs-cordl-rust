use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.Util", "RenderGraphUtils", feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils")]
    class RenderGraphUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitFilterMode")]
            pub BlitFilterMode = crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_BlitFilterMode;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitMaterialParameters")]
            pub BlitMaterialParameters = crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_BlitMaterialParameters;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitMaterialPassData")]
            pub BlitMaterialPassData = crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_BlitMaterialPassData;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitPassData")]
            pub BlitPassData = crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_BlitPassData;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+CopyPassData")]
            pub CopyPassData = crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_CopyPassData;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+FullScreenGeometryType")]
            pub FullScreenGeometryType = crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_FullScreenGeometryType;
        }
        methods {
            static fn AddBlitPass_RenderGraphUtils_BlitMaterialParameters_Il2CppString__cordl_bool_Il2CppString1(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, blitParameters: crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_BlitMaterialParameters, passName: __il::Gc<__il::Il2CppString>, returnBuilder: bool, file: __il::Gc<__il::Il2CppString>, line: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder> = "AddBlitPass";
            static fn AddBlitPass_TextureHandle_TextureHandle_Vector2_Vector2_i32_i32_i32_i32_i32_RenderGraphUtils_BlitFilterMode_Il2CppString__cordl_bool_Il2CppString_i32_0(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, scale: crate::UnityEngine::Vector2, offset: crate::UnityEngine::Vector2, sourceSlice: i32, destinationSlice: i32, numSlices: i32, sourceMip: i32, destinationMip: i32, numMips: i32, filterMode: crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_BlitFilterMode, passName: __il::Gc<__il::Il2CppString>, returnBuilder: bool, file: __il::Gc<__il::Il2CppString>, line: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder> = "AddBlitPass";
            static fn AddCopyPass_Il2CppString__cordl_bool_Il2CppString0(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, passName: __il::Gc<__il::Il2CppString>, returnBuilder: bool, file: __il::Gc<__il::Il2CppString>, line: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder> = "AddCopyPass";
            static fn AddCopyPass_i32_i32_i32_Il2CppString_Il2CppString_i32_1(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, sourceSlice: i32, destinationSlice: i32, sourceMip: i32, destinationMip: i32, passName: __il::Gc<__il::Il2CppString>, file: __il::Gc<__il::Il2CppString>, line: i32) = "AddCopyPass";
            static fn BlitMaterialRenderFunc(data: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_BlitMaterialPassData>, context: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::UnsafeGraphContext>);
            static fn BlitRenderFunc(data: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_BlitPassData>, context: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::UnsafeGraphContext>);
            static fn CanAddCopyPass(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) -> bool;
            static fn CanAddCopyPassMSAA_0() -> bool = "CanAddCopyPassMSAA";
            static fn CanAddCopyPassMSAA_ByRef1(sourceDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>) -> bool = "CanAddCopyPassMSAA";
            static fn CanAddCopyPassMSAA__cordl_bool2(bindTextureMS: bool) -> bool = "CanAddCopyPassMSAA";
            static fn CopyRenderFunc(data: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_CopyPassData>, rgContext: crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext);
            static fn IsFramebufferFetchEmulationMSAASupportedOnCurrentPlatform() -> bool;
            static fn IsFramebufferFetchEmulationSupportedOnCurrentPlatform() -> bool;
            static fn IsFramebufferFetchSupportedOnCurrentPlatform(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, tex: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> bool;
            static fn IsTextureXR(destDesc: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RenderTargetInfo>, sourceSlice: i32, destinationSlice: i32, numSlices: i32, numMips: i32) -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitFilterMode"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.Util", "RenderGraphUtils/BlitFilterMode")]
    enum RenderGraphUtils_BlitFilterMode: i32 {
        ClampBilinear = 1i32,
        ClampNearest = 0i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitMaterialParameters"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.Util", "RenderGraphUtils/BlitMaterialParameters", feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitMaterialParameters")]
    struct RenderGraphUtils_BlitMaterialParameters {
        fields {
            pub source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub scale: crate::UnityEngine::Vector2,
            pub offset: crate::UnityEngine::Vector2,
            pub sourceSlice: i32,
            pub destinationSlice: i32,
            pub numSlices: i32,
            pub sourceMip: i32,
            pub destinationMip: i32,
            pub numMips: i32,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub shaderPass: i32,
            pub propertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub sourceTexturePropertyID: i32,
            pub sourceSlicePropertyID: i32,
            pub sourceMipPropertyID: i32,
            pub scaleBiasPropertyID: i32,
            pub geometry: crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_FullScreenGeometryType,
        }
        methods {
            inst fn _ctor_Material_i32_0(source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32) = ".ctor";
            inst fn _ctor_Material_i32_MaterialPropertyBlock_RenderGraphUtils_FullScreenGeometryType_i32_i32_i32_4(source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32, mpb: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, geometry: crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_FullScreenGeometryType, sourceTexturePropertyID: i32, sourceSlicePropertyID: i32, sourceMipPropertyID: i32) = ".ctor";
            inst fn _ctor_Material_i32_MaterialPropertyBlock_i32_i32_i32_i32_i32_i32_RenderGraphUtils_FullScreenGeometryType_i32_i32_i32_2(source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32, mpb: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, destinationSlice: i32, destinationMip: i32, numSlices: i32, numMips: i32, sourceSlice: i32, sourceMip: i32, geometry: crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_FullScreenGeometryType, sourceTexturePropertyID: i32, sourceSlicePropertyID: i32, sourceMipPropertyID: i32) = ".ctor";
            inst fn _ctor_Vector2_Vector2_Material_i32_1(source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, scale: crate::UnityEngine::Vector2, offset: crate::UnityEngine::Vector2, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32) = ".ctor";
            inst fn _ctor_Vector2_Vector2_Material_i32_MaterialPropertyBlock_RenderGraphUtils_FullScreenGeometryType_i32_i32_i32_i32_5(source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, scale: crate::UnityEngine::Vector2, offset: crate::UnityEngine::Vector2, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32, mpb: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, geometry: crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_FullScreenGeometryType, sourceTexturePropertyID: i32, sourceSlicePropertyID: i32, sourceMipPropertyID: i32, scaleBiasPropertyID: i32) = ".ctor";
            inst fn _ctor_Vector2_Vector2_Material_i32_MaterialPropertyBlock_i32_i32_i32_i32_i32_i32_RenderGraphUtils_FullScreenGeometryType_i32_i32_i32_i32_3(source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, scale: crate::UnityEngine::Vector2, offset: crate::UnityEngine::Vector2, material: __il::Gc<crate::UnityEngine::Material>, shaderPass: i32, mpb: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, destinationSlice: i32, destinationMip: i32, numSlices: i32, numMips: i32, sourceSlice: i32, sourceMip: i32, geometry: crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_FullScreenGeometryType, sourceTexturePropertyID: i32, sourceSlicePropertyID: i32, sourceMipPropertyID: i32, scaleBiasPropertyID: i32) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitMaterialPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.Util", "RenderGraphUtils/BlitMaterialPassData", feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitMaterialPassData")]
    class RenderGraphUtils_BlitMaterialPassData: __il::Il2CppObject {
        fields {
            pub sourceTexturePropertyID: i32,
            pub source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub scale: crate::UnityEngine::Vector2,
            pub offset: crate::UnityEngine::Vector2,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub shaderPass: i32,
            pub propertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub sourceSlice: i32,
            pub destinationSlice: i32,
            pub numSlices: i32,
            pub sourceMip: i32,
            pub destinationMip: i32,
            pub numMips: i32,
            pub geometry: crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_FullScreenGeometryType,
            pub sourceSlicePropertyID: i32,
            pub sourceMipPropertyID: i32,
            pub scaleBiasPropertyID: i32,
            pub isXR: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.Util", "RenderGraphUtils/BlitPassData", feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+BlitPassData")]
    class RenderGraphUtils_BlitPassData: __il::Il2CppObject {
        fields {
            pub source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub scale: crate::UnityEngine::Vector2,
            pub offset: crate::UnityEngine::Vector2,
            pub sourceSlice: i32,
            pub destinationSlice: i32,
            pub numSlices: i32,
            pub sourceMip: i32,
            pub destinationMip: i32,
            pub numMips: i32,
            pub filterMode: crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtils_BlitFilterMode,
            pub isXR: bool,
            pub isDepth: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+CopyPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.Util", "RenderGraphUtils/CopyPassData", feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+CopyPassData")]
    class RenderGraphUtils_CopyPassData: __il::Il2CppObject {
        fields {
            pub isMSAA: bool,
            pub force2DForXR: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtils+FullScreenGeometryType"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.Util", "RenderGraphUtils/FullScreenGeometryType")]
    enum RenderGraphUtils_FullScreenGeometryType: i32 {
        Mesh = 0i32,
        ProceduralQuad = 2i32,
        ProceduralTriangle = 1i32,
    }
}
