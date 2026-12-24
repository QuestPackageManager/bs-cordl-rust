use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetShaderDefaults")]
cordl_type! {
    #[il2cpp("", "SetShaderDefaults", feature = "SetShaderDefaults")]
    class SetShaderDefaults: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, marker = UnityObject {
        fields {
            pub _pass: __il::Gc<crate::GlobalNamespace::SetShaderDefaultsPass>,
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(7) fn Create();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
