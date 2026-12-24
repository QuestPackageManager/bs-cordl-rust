use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SwitchGameObjectEffectTarget")]
cordl_type! {
    #[il2cpp("", "SwitchGameObjectEffectTarget", feature = "SwitchGameObjectEffectTarget")]
    class SwitchGameObjectEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _gameObject01: __il::Gc<crate::UnityEngine::GameObject>,
            pub _gameObject02: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            ctor fn New();
            inst fn SetFloat(value: f32);
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
