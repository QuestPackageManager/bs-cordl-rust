use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockFloatCurve")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockFloatCurve", feature = "MaterialPropertyBlockFloatCurve")]
    class MaterialPropertyBlockFloatCurve: crate::GlobalNamespace::MaterialPropertyBlockAnimator, marker = UnityObject {
        fields {
            pub _curve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _valueMultiplier: f32,
            pub _speedMultiplier: f32,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetProperty();
            inst fn _ctor() = ".ctor";
        }
    }
}
