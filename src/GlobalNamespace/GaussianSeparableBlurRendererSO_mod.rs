use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GaussianSeparableBlurRendererSO")]
cordl_type! {
    #[il2cpp("", "GaussianSeparableBlurRendererSO", feature = "GaussianSeparableBlurRendererSO")]
    class GaussianSeparableBlurRendererSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
