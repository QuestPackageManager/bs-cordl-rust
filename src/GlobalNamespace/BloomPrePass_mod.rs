use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePass")]
cordl_type! {
    #[il2cpp("", "BloomPrePass", feature = "BloomPrePass")]
    class BloomPrePass: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _bloomPrepassRenderer: __il::Gc<crate::GlobalNamespace::BloomPrePassRendererSO>,
            pub _bloomPrePassEffectContainer: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectContainerSO>,
            pub _bloomPrePassRenderData: __il::Gc<crate::GlobalNamespace::BloomPrePassRenderDataSO>,
            pub _mode: crate::GlobalNamespace::BloomPrePass_Mode,
            pub _renderData: __il::Gc<crate::GlobalNamespace::BloomPrePassRenderDataSO_Data>,
        }
        types {
            #[cfg(feature = "BloomPrePass+Mode")]
            pub Mode = crate::GlobalNamespace::BloomPrePass_Mode;
        }
        methods {
            inst fn Awake();
            inst fn CopyComponent(bloomPrePass: __il::Gc<crate::GlobalNamespace::BloomPrePass>);
            inst fn LazyInit();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetMode(mode: crate::GlobalNamespace::BloomPrePass_Mode);
            inst fn _ctor() = ".ctor";
            inst fn get_container() -> __il::Gc<crate::GlobalNamespace::BloomPrePassEffectContainerSO>;
            inst fn get_passRenderer() -> __il::Gc<crate::GlobalNamespace::BloomPrePassRendererSO>;
            inst fn get_renderData() -> __il::Gc<crate::GlobalNamespace::BloomPrePassRenderDataSO_Data>;
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePass+Mode")]
cordl_type! {
    #[il2cpp("", "BloomPrePass/Mode")]
    enum BloomPrePass_Mode: i32 {
        RenderAndSetData = 0i32,
        SetDataOnly = 1i32,
    }
}
