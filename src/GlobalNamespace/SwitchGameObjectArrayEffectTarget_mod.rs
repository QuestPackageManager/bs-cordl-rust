use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SwitchGameObjectArrayEffectTarget")]
cordl_type! {
    #[il2cpp("", "SwitchGameObjectArrayEffectTarget", feature = "SwitchGameObjectArrayEffectTarget")]
    class SwitchGameObjectArrayEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub gameObjects: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::SwitchGameObjectArrayEffectTarget_GameObjectActivation>>,
        }
        types {
            #[cfg(feature = "SwitchGameObjectArrayEffectTarget+GameObjectActivation")]
            pub GameObjectActivation = crate::GlobalNamespace::SwitchGameObjectArrayEffectTarget_GameObjectActivation;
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
#[cfg(feature = "cordl_class_SwitchGameObjectArrayEffectTarget+GameObjectActivation")]
cordl_type! {
    #[il2cpp("", "SwitchGameObjectArrayEffectTarget/GameObjectActivation", feature = "SwitchGameObjectArrayEffectTarget+GameObjectActivation")]
    struct SwitchGameObjectArrayEffectTarget_GameObjectActivation {
        fields {
            pub threshold: f32,
            pub gameObject: __il::Gc<crate::UnityEngine::GameObject>,
        }
    }
}
