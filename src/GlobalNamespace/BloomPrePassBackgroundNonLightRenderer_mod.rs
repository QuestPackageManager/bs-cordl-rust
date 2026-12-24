use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundNonLightRenderer")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundNonLightRenderer", feature = "BloomPrePassBackgroundNonLightRenderer")]
    class BloomPrePassBackgroundNonLightRenderer: crate::GlobalNamespace::BloomPrePassBackgroundNonLightRendererCore, marker = UnityObject {
        fields {
            pub _renderer: __il::Gc<crate::UnityEngine::Renderer>,
            pub _meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _isPartOfInstancedRendering: bool,
            pub _cachedTransform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            virtual(10) fn Awake();
            virtual(9) fn InitIfNeeded();
            ctor fn New();
            virtual(4) fn OnEnable();
            virtual(6) fn OnValidate();
            inst fn SetRenderer(renderer: __il::Gc<crate::UnityEngine::Renderer>);
            inst fn _ctor() = ".ctor";
            inst fn get_cachedTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_meshFilter() -> __il::Gc<crate::UnityEngine::MeshFilter>;
            virtual(8) fn get_renderer() -> __il::Gc<crate::UnityEngine::Renderer>;
            inst fn set_isPartOfInstancedRendering(value: bool);
        }
    }
}
