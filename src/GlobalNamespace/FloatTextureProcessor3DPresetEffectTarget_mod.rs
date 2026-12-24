use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatTextureProcessor3DPresetEffectTarget")]
cordl_type! {
    #[il2cpp("", "FloatTextureProcessor3DPresetEffectTarget", feature = "FloatTextureProcessor3DPresetEffectTarget")]
    class FloatTextureProcessor3DPresetEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _textureProcessor3D: __il::Gc<crate::GlobalNamespace::TextureProcessor3D>,
            pub _valueBounds: crate::UnityEngine::Vector2,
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
