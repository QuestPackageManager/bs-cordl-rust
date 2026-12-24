use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ScrollToTopOnEnable")]
cordl_type! {
    #[il2cpp("HMUI", "ScrollToTopOnEnable", feature = "HMUI+ScrollToTopOnEnable")]
    class ScrollToTopOnEnable: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _scrollView: __il::Gc<crate::HMUI::ScrollView>,
        }
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
