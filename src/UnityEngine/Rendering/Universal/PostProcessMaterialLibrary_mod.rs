use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessMaterialLibrary")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessMaterialLibrary", feature = "UnityEngine+Rendering+Universal+PostProcessMaterialLibrary")]
    class PostProcessMaterialLibrary: __il::Il2CppObject {
        fields {
            pub stopNaN: __il::Gc<crate::UnityEngine::Material>,
            pub subpixelMorphologicalAntialiasing: __il::Gc<crate::UnityEngine::Material>,
            pub gaussianDepthOfField: __il::Gc<crate::UnityEngine::Material>,
            pub gaussianDepthOfFieldCoC: __il::Gc<crate::UnityEngine::Material>,
            pub bokehDepthOfField: __il::Gc<crate::UnityEngine::Material>,
            pub bokehDepthOfFieldCoC: __il::Gc<crate::UnityEngine::Material>,
            pub temporalAntialiasing: __il::Gc<crate::UnityEngine::Material>,
            pub motionBlur: __il::Gc<crate::UnityEngine::Material>,
            pub paniniProjection: __il::Gc<crate::UnityEngine::Material>,
            pub bloom: __il::Gc<crate::UnityEngine::Material>,
            pub bloomUpsample: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub lensFlareScreenSpace: __il::Gc<crate::UnityEngine::Material>,
            pub lensFlareDataDriven: __il::Gc<crate::UnityEngine::Material>,
            pub uber: __il::Gc<crate::UnityEngine::Material>,
            pub scalingSetup: __il::Gc<crate::UnityEngine::Material>,
            pub easu: __il::Gc<crate::UnityEngine::Material>,
            pub finalPass: __il::Gc<crate::UnityEngine::Material>,
            pub m_Resources: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>,
        }
        methods {
            inst fn Cleanup();
            inst fn Load(shader: __il::Gc<crate::UnityEngine::Shader>) -> __il::Gc<crate::UnityEngine::Material>;
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>);
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>) = ".ctor";
            inst fn get_resources() -> __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>;
        }
    }
}
