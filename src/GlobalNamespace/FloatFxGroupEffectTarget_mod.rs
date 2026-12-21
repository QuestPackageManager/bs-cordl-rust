use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxGroupEffectTarget")]
cordl_type! {
    #[il2cpp("", "FloatFxGroupEffectTarget", feature = "FloatFxGroupEffectTarget")]
    class FloatFxGroupEffectTarget: crate::UnityEngine::MonoBehaviour {
        methods {
            ctor fn New();
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
