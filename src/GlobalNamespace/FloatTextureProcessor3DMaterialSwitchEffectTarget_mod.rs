use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatTextureProcessor3DMaterialSwitchEffectTarget")]
cordl_type! {
    #[il2cpp("", "FloatTextureProcessor3DMaterialSwitchEffectTarget", feature = "FloatTextureProcessor3DMaterialSwitchEffectTarget")]
    class FloatTextureProcessor3DMaterialSwitchEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _materialArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub _valueBounds: crate::UnityEngine::Vector2,
            pub _gridElementControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GridElementController>>>,
            pub _materialIndex: i32,
            pub _oldMaterialIndex: i32,
        }
        methods {
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnValidate();
            inst fn SetFloat(value: f32);
            inst fn SetMaterialsIfNeeded();
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
