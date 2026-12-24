use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineEditorResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineEditorResources", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineEditorResources")]
    class UniversalRenderPipelineEditorResources: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub shaders: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineEditorResources_ShaderResources>,
            pub materials: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineEditorResources_MaterialResources>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineEditorResources+MaterialResources")]
            pub MaterialResources = crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineEditorResources_MaterialResources;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineEditorResources+ShaderResources")]
            pub ShaderResources = crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineEditorResources_ShaderResources;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineEditorResources+MaterialResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineEditorResources/MaterialResources", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineEditorResources+MaterialResources")]
    class UniversalRenderPipelineEditorResources_MaterialResources: __il::Il2CppObject {
        fields {
            pub lit: __il::Gc<crate::UnityEngine::Material>,
            pub particleLit: __il::Gc<crate::UnityEngine::Material>,
            pub terrainLit: __il::Gc<crate::UnityEngine::Material>,
            pub decal: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineEditorResources+ShaderResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineEditorResources/ShaderResources", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineEditorResources+ShaderResources")]
    class UniversalRenderPipelineEditorResources_ShaderResources: __il::Il2CppObject {
        fields {
            pub autodeskInteractivePS: __il::Gc<crate::UnityEngine::Shader>,
            pub autodeskInteractiveTransparentPS: __il::Gc<crate::UnityEngine::Shader>,
            pub autodeskInteractiveMaskedPS: __il::Gc<crate::UnityEngine::Shader>,
            pub terrainDetailLitPS: __il::Gc<crate::UnityEngine::Shader>,
            pub terrainDetailGrassPS: __il::Gc<crate::UnityEngine::Shader>,
            pub terrainDetailGrassBillboardPS: __il::Gc<crate::UnityEngine::Shader>,
            pub defaultSpeedTree7PS: __il::Gc<crate::UnityEngine::Shader>,
            pub defaultSpeedTree8PS: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
