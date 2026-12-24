use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatTextureProcessor3DMappingFloatEffectTarget")]
cordl_type! {
    #[il2cpp("", "FloatTextureProcessor3DMappingFloatEffectTarget", feature = "FloatTextureProcessor3DMappingFloatEffectTarget")]
    class FloatTextureProcessor3DMappingFloatEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _material: __il::Gc<crate::UnityEngine::Material>,
            pub _useSlave: bool,
            pub _slaveMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _mapping: crate::GlobalNamespace::FloatTextureProcessor3DMappingFloatEffectTarget_TextureProcessor3DMapping,
            pub _valueBounds: crate::UnityEngine::Vector2,
            pub _invertAxis: bool,
            pub _invertAxisSlave: bool,
        }
        types {
            #[cfg(feature = "FloatTextureProcessor3DMappingFloatEffectTarget+TextureProcessor3DMapping")]
            pub TextureProcessor3DMapping = crate::GlobalNamespace::FloatTextureProcessor3DMappingFloatEffectTarget_TextureProcessor3DMapping;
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
#[cfg(
    feature = "cordl_class_FloatTextureProcessor3DMappingFloatEffectTarget+TextureProcessor3DMapping"
)]
cordl_type! {
    #[il2cpp("", "FloatTextureProcessor3DMappingFloatEffectTarget/TextureProcessor3DMapping")]
    enum FloatTextureProcessor3DMappingFloatEffectTarget_TextureProcessor3DMapping: i32 {
        EmissiveModulationStrength = 4i32,
        MaxScale = 2i32,
        RadialDisplacementScale = 1i32,
        RotationMultiplier = 3i32,
        XYZDisplacementScale = 0i32,
    }
}
