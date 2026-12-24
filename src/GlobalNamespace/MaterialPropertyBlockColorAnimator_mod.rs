use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockColorAnimator")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockColorAnimator", feature = "MaterialPropertyBlockColorAnimator")]
    class MaterialPropertyBlockColorAnimator: crate::GlobalNamespace::MaterialPropertyBlockAnimator, marker = UnityObject {
        fields {
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetProperty();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn set_color(value: crate::UnityEngine::Color);
        }
    }
}
