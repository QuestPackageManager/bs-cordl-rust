use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Parametric3SliceSpriteWidthEndFloatFxEffectTarget")]
cordl_type! {
    #[il2cpp("", "Parametric3SliceSpriteWidthEndFloatFxEffectTarget", feature = "Parametric3SliceSpriteWidthEndFloatFxEffectTarget")]
    class Parametric3SliceSpriteWidthEndFloatFxEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _parametric3SliceSpriteController: __il::Gc<crate::GlobalNamespace::Parametric3SliceSpriteController>,
            pub _valueBounds: crate::UnityEngine::Vector2,
            pub _valueMultiplier: f32,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
