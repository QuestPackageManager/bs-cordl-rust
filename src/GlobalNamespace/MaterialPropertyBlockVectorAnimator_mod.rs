use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockVectorAnimator")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockVectorAnimator", feature = "MaterialPropertyBlockVectorAnimator")]
    class MaterialPropertyBlockVectorAnimator: crate::GlobalNamespace::MaterialPropertyBlockAnimator, marker = UnityObject {
        fields {
            pub _vector: crate::UnityEngine::Vector4,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetProperty();
            inst fn _ctor() = ".ctor";
        }
    }
}
