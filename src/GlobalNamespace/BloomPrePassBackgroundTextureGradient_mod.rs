use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundTextureGradient")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundTextureGradient", feature = "BloomPrePassBackgroundTextureGradient")]
    class BloomPrePassBackgroundTextureGradient: crate::GlobalNamespace::BloomPrePassNonLightPass, contract = BloomPrePassBackgroundTextureGradient_Methods, marker = UnityObject {
        fields {
            pub _tintColor: crate::UnityEngine::Color,
            pub _texture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _material: __il::Gc<crate::UnityEngine::Material>,
        }
        consts {
            kSkyGradientShaderName: &'static str = "Hidden/SkyGradient";
            kTextureWidth: i32 = 128i32;
            kUseToneMappingKeyword: &'static str = "USE_TONE_MAPPING";
        }
        methods {
            inst fn InitIfNeeded();
            ctor fn New();
            inst fn OnDestroy();
            virtual(6) fn OnValidate();
            virtual(7) fn Render(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, dest: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, viewMatrix: crate::UnityEngine::Matrix4x4, projectionMatrix: crate::UnityEngine::Matrix4x4);
            inst fn Start();
            inst fn UpdateGradientTexture();
            abstract(8) fn UpdatePixels(pixels: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Color32>, numberOfPixels: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_tintColor() -> crate::UnityEngine::Color;
            inst fn set_tintColor(value: crate::UnityEngine::Color);
        }
    }
}
