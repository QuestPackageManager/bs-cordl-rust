use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRVignette")]
cordl_type! {
    #[il2cpp("", "OVRVignette", feature = "OVRVignette")]
    class OVRVignette: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub VignetteShader: __il::Gc<crate::UnityEngine::Shader>,
            pub MeshComplexity: crate::GlobalNamespace::OVRVignette_MeshComplexityLevel,
            pub Falloff: crate::GlobalNamespace::OVRVignette_FalloffType,
            pub VignetteFieldOfView: f32,
            pub VignetteAspectRatio: f32,
            pub VignetteFalloffDegrees: f32,
            pub VignetteColor: crate::UnityEngine::Color,
            pub WriteStencil: bool,
            pub OpaqueStencilValue: i32,
            pub TransparentStencilValue: i32,
            pub WriteColor: bool,
            pub _Camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _OpaqueMeshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _TransparentMeshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _OpaqueMeshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _TransparentMeshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _OpaqueMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _TransparentMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _OpaqueMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _TransparentMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _ShaderScaleAndOffset0Property: i32,
            pub _ShaderScaleAndOffset1Property: i32,
            pub _ShaderStencilRefProperty: i32,
            pub _ShaderStencilOpProperty: i32,
            pub _ShaderColorMaskProperty: i32,
            pub _TransparentScaleAndOffset0: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _TransparentScaleAndOffset1: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _OpaqueScaleAndOffset0: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _OpaqueScaleAndOffset1: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _OpaqueVignetteVisible: bool,
            pub _TransparentVignetteVisible: bool,
        }
        types {
            #[cfg(feature = "OVRVignette+FalloffType")]
            pub FalloffType = crate::GlobalNamespace::OVRVignette_FalloffType;
            #[cfg(feature = "OVRVignette+MeshComplexityLevel")]
            pub MeshComplexityLevel = crate::GlobalNamespace::OVRVignette_MeshComplexityLevel;
        }
        methods {
            inst fn Awake();
            inst fn BuildMaterials();
            inst fn BuildMeshes();
            inst fn DisableRenderers();
            inst fn EnableRenderers();
            inst fn GetTanFovAndOffsetForMonoEye(tanFovX: __il::ByRefMut<f32>, tanFovY: __il::ByRefMut<f32>, offsetX: __il::ByRefMut<f32>, offsetY: __il::ByRefMut<f32>);
            inst fn GetTanFovAndOffsetForStereoEye(eye: crate::UnityEngine::Camera_StereoscopicEye, tanFovX: __il::ByRefMut<f32>, tanFovY: __il::ByRefMut<f32>, offsetX: __il::ByRefMut<f32>, offsetY: __il::ByRefMut<f32>);
            inst fn GetTriangleCount() -> i32;
            inst fn Initialize();
            ctor fn New();
            inst fn OnBeginCameraRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnPostRender();
            inst fn OnPreCull();
            inst fn Update();
            inst fn VisibilityTest(scaleX: f32, scaleY: f32, offsetX: f32, offsetY: f32) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRVignette+FalloffType")]
cordl_type! {
    #[il2cpp("", "OVRVignette/FalloffType")]
    enum OVRVignette_FalloffType: i32 {
        Linear = 0i32,
        Quadratic = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRVignette+MeshComplexityLevel")]
cordl_type! {
    #[il2cpp("", "OVRVignette/MeshComplexityLevel")]
    enum OVRVignette_MeshComplexityLevel: i32 {
        Detailed = 3i32,
        Normal = 2i32,
        Simple = 1i32,
        VeryDetailed = 4i32,
        VerySimple = 0i32,
    }
}
