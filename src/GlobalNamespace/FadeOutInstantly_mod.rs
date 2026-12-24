use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FadeOutInstantly")]
cordl_type! {
    #[il2cpp("", "FadeOutInstantly", feature = "FadeOutInstantly")]
    class FadeOutInstantly: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _fadeInOut: __il::Gc<crate::GlobalNamespace::FadeInOutController>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
