use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatTextureProcessor3DMappingVectorEffectTarget")]
cordl_type! {
    #[il2cpp("", "FloatTextureProcessor3DMappingVectorEffectTarget", feature = "FloatTextureProcessor3DMappingVectorEffectTarget")]
    class FloatTextureProcessor3DMappingVectorEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _material: __il::Gc<crate::UnityEngine::Material>,
            pub _useSlave: bool,
            pub _slaveMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _mapping: crate::GlobalNamespace::FloatTextureProcessor3DMappingVectorEffectTarget_TextureProcessor3DMapping,
            pub _channel: crate::GlobalNamespace::FloatTextureProcessor3DMappingVectorEffectTarget_TextureProcessor3DChannel,
            pub _valueBounds: crate::UnityEngine::Vector2,
            pub _invertAxis: bool,
            pub _invertAxisSlave: bool,
            pub _fullVector4: crate::UnityEngine::Vector4,
            pub _fullVector4Slave: crate::UnityEngine::Vector4,
        }
        types {
            #[cfg(feature = "FloatTextureProcessor3DMappingVectorEffectTarget+TextureProcessor3DChannel")]
            pub TextureProcessor3DChannel = crate::GlobalNamespace::FloatTextureProcessor3DMappingVectorEffectTarget_TextureProcessor3DChannel;
            #[cfg(feature = "FloatTextureProcessor3DMappingVectorEffectTarget+TextureProcessor3DMapping")]
            pub TextureProcessor3DMapping = crate::GlobalNamespace::FloatTextureProcessor3DMappingVectorEffectTarget_TextureProcessor3DMapping;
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
    feature = "cordl_class_FloatTextureProcessor3DMappingVectorEffectTarget+TextureProcessor3DChannel"
)]
cordl_type! {
    #[il2cpp("", "FloatTextureProcessor3DMappingVectorEffectTarget/TextureProcessor3DChannel")]
    enum FloatTextureProcessor3DMappingVectorEffectTarget_TextureProcessor3DChannel: i32 {
        A = 0i32,
        B = 1i32,
        C = 2i32,
        D = 3i32,
    }
}
#[cfg(
    feature = "cordl_class_FloatTextureProcessor3DMappingVectorEffectTarget+TextureProcessor3DMapping"
)]
cordl_type! {
    #[il2cpp("", "FloatTextureProcessor3DMappingVectorEffectTarget/TextureProcessor3DMapping")]
    enum FloatTextureProcessor3DMappingVectorEffectTarget_TextureProcessor3DMapping: i32 {
        Emissive = 6i32,
        RadialDisplacement = 3i32,
        Rotation = 5i32,
        Scale = 4i32,
        XDisplacement = 0i32,
        YDisplacement = 1i32,
        ZDisplacement = 2i32,
    }
}
