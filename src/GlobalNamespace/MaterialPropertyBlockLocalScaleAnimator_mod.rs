use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockLocalScaleAnimator")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockLocalScaleAnimator", feature = "MaterialPropertyBlockLocalScaleAnimator")]
    class MaterialPropertyBlockLocalScaleAnimator: crate::GlobalNamespace::MaterialPropertyBlockAnimator, marker = UnityObject {
        fields {
            pub _targetTransform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetProperty();
            inst fn _ctor() = ".ctor";
        }
    }
}
