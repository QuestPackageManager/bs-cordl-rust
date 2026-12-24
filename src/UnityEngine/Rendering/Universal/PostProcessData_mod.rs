use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessData", feature = "UnityEngine+Rendering+Universal+PostProcessData")]
    class PostProcessData: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub shaders: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData_ShaderResources>,
            pub textures: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData_TextureResources>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessData+ShaderResources")]
            pub ShaderResources = crate::UnityEngine::Rendering::Universal::PostProcessData_ShaderResources;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessData+TextureResources")]
            pub TextureResources = crate::UnityEngine::Rendering::Universal::PostProcessData_TextureResources;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessData+ShaderResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessData/ShaderResources", feature = "UnityEngine+Rendering+Universal+PostProcessData+ShaderResources")]
    class PostProcessData_ShaderResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub stopNanPS: __il::Gc<crate::UnityEngine::Shader>,
            pub subpixelMorphologicalAntialiasingPS: __il::Gc<crate::UnityEngine::Shader>,
            pub gaussianDepthOfFieldPS: __il::Gc<crate::UnityEngine::Shader>,
            pub bokehDepthOfFieldPS: __il::Gc<crate::UnityEngine::Shader>,
            pub cameraMotionBlurPS: __il::Gc<crate::UnityEngine::Shader>,
            pub paniniProjectionPS: __il::Gc<crate::UnityEngine::Shader>,
            pub lutBuilderLdrPS: __il::Gc<crate::UnityEngine::Shader>,
            pub lutBuilderHdrPS: __il::Gc<crate::UnityEngine::Shader>,
            pub bloomPS: __il::Gc<crate::UnityEngine::Shader>,
            pub temporalAntialiasingPS: __il::Gc<crate::UnityEngine::Shader>,
            pub LensFlareDataDrivenPS: __il::Gc<crate::UnityEngine::Shader>,
            pub LensFlareScreenSpacePS: __il::Gc<crate::UnityEngine::Shader>,
            pub scalingSetupPS: __il::Gc<crate::UnityEngine::Shader>,
            pub easuPS: __il::Gc<crate::UnityEngine::Shader>,
            pub uberPostPS: __il::Gc<crate::UnityEngine::Shader>,
            pub finalPostPassPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_ShaderResourcesVersion: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isAvailableInPlayerBuild() -> bool;
            inst fn get_version() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessData+TextureResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessData/TextureResources", feature = "UnityEngine+Rendering+Universal+PostProcessData+TextureResources")]
    class PostProcessData_TextureResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub blueNoise16LTex: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>,
            pub filmGrainTex: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>,
            pub smaaAreaTex: __il::Gc<crate::UnityEngine::Texture2D>,
            pub smaaSearchTex: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_TexturesResourcesVersion: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isAvailableInPlayerBuild() -> bool;
            inst fn get_version() -> i32;
        }
    }
}
