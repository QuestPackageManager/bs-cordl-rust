use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxGroupEffectTarget")]
cordl_type! {
    #[il2cpp("", "FloatFxGroupEffectTarget", feature = "FloatFxGroupEffectTarget")]
    class FloatFxGroupEffectTarget: crate::UnityEngine::MonoBehaviour, contract = FloatFxGroupEffectTarget_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            abstract(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            abstract(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
