use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockFloatAnimator")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockFloatAnimator", feature = "MaterialPropertyBlockFloatAnimator")]
    class MaterialPropertyBlockFloatAnimator: crate::GlobalNamespace::MaterialPropertyBlockAnimator, marker = UnityObject {
        fields {
            pub _value: f32,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetProperty();
            inst fn _ctor() = ".ctor";
        }
    }
}
