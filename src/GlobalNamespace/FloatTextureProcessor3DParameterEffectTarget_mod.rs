use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatTextureProcessor3DParameterEffectTarget")]
cordl_type! {
    #[il2cpp("", "FloatTextureProcessor3DParameterEffectTarget", feature = "FloatTextureProcessor3DParameterEffectTarget")]
    class FloatTextureProcessor3DParameterEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _textureProcessor3D: __il::Gc<crate::GlobalNamespace::TextureProcessor3D>,
            pub _parameter: crate::GlobalNamespace::FloatTextureProcessor3DParameterEffectTarget_TextureProcessor3DParameter,
            pub _channel: crate::GlobalNamespace::FloatTextureProcessor3DParameterEffectTarget_TextureProcessor3DChannel,
            pub _valueBounds: crate::UnityEngine::Vector2,
        }
        types {
            #[cfg(feature = "FloatTextureProcessor3DParameterEffectTarget+TextureProcessor3DChannel")]
            pub TextureProcessor3DChannel = crate::GlobalNamespace::FloatTextureProcessor3DParameterEffectTarget_TextureProcessor3DChannel;
            #[cfg(feature = "FloatTextureProcessor3DParameterEffectTarget+TextureProcessor3DParameter")]
            pub TextureProcessor3DParameter = crate::GlobalNamespace::FloatTextureProcessor3DParameterEffectTarget_TextureProcessor3DParameter;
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
    feature = "cordl_class_FloatTextureProcessor3DParameterEffectTarget+TextureProcessor3DChannel"
)]
cordl_type! {
    #[il2cpp("", "FloatTextureProcessor3DParameterEffectTarget/TextureProcessor3DChannel")]
    enum FloatTextureProcessor3DParameterEffectTarget_TextureProcessor3DChannel: i32 {
        A = 0i32,
        B = 1i32,
        C = 2i32,
        D = 3i32,
    }
}
#[cfg(
    feature = "cordl_class_FloatTextureProcessor3DParameterEffectTarget+TextureProcessor3DParameter"
)]
cordl_type! {
    #[il2cpp("", "FloatTextureProcessor3DParameterEffectTarget/TextureProcessor3DParameter")]
    enum FloatTextureProcessor3DParameterEffectTarget_TextureProcessor3DParameter: i32 {
        ComputeKernel = 0i32,
        OutputOffset = 7i32,
        Param1 = 5i32,
        Param2 = 6i32,
        Phase = 4i32,
        SpatialScale = 3i32,
        Speed = 2i32,
        TextureIndex = 1i32,
    }
}
