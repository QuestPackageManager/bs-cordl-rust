use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpectrogramMultiplierFloatFxEffectTarget")]
cordl_type! {
    #[il2cpp("", "SpectrogramMultiplierFloatFxEffectTarget", feature = "SpectrogramMultiplierFloatFxEffectTarget")]
    class SpectrogramMultiplierFloatFxEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _spectrogram: __il::Gc<crate::GlobalNamespace::SpectrogramRowPropertyAnimator>,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
