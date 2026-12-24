use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetFrustumPlanes")]
cordl_type! {
    #[il2cpp("", "SetFrustumPlanes", feature = "SetFrustumPlanes")]
    class SetFrustumPlanes: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, fields_at = 0x19, marker = UnityObject {
        fields {
            pub Visualise: bool,
            pub _pass: __il::Gc<crate::GlobalNamespace::SetFrustumPlanesPass>,
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(7) fn Create();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
