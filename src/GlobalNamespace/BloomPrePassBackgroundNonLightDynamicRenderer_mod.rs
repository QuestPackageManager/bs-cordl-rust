use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundNonLightDynamicRenderer")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundNonLightDynamicRenderer", feature = "BloomPrePassBackgroundNonLightDynamicRenderer")]
    class BloomPrePassBackgroundNonLightDynamicRenderer: crate::GlobalNamespace::BloomPrePassBackgroundNonLightRendererCore, marker = UnityObject {
        fields {
            pub _renderer: __il::Gc<crate::UnityEngine::Renderer>,
        }
        methods {
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn SetRenderer(renderer: __il::Gc<crate::UnityEngine::Renderer>);
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_renderer() -> __il::Gc<crate::UnityEngine::Renderer>;
        }
    }
}
