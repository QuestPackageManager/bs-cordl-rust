use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SortingLayer")]
cordl_type! {
    #[il2cpp("", "SortingLayer", feature = "SortingLayer")]
    class SortingLayer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _renderer: __il::Gc<crate::UnityEngine::Renderer>,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_renderer() -> __il::Gc<crate::UnityEngine::Renderer>;
        }
    }
}
