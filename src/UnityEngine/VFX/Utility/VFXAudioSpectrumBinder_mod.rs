use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXAudioSpectrumBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXAudioSpectrumBinder", feature = "UnityEngine+VFX+Utility+VFXAudioSpectrumBinder")]
    class VFXAudioSpectrumBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_CountProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_TextureProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub FFTWindow: crate::UnityEngine::FFTWindow,
            pub Samples: u32,
            pub Mode: crate::UnityEngine::VFX::Utility::VFXAudioSpectrumBinder_AudioSourceMode,
            pub AudioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub m_Texture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_AudioCache: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_ColorCache: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+Utility+VFXAudioSpectrumBinder+AudioSourceMode")]
            pub AudioSourceMode = crate::UnityEngine::VFX::Utility::VFXAudioSpectrumBinder_AudioSourceMode;
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn UpdateTexture();
            inst fn _ctor() = ".ctor";
            inst fn get_CountProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TextureProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn set_CountProperty(value: __il::Gc<__il::Il2CppString>);
            inst fn set_TextureProperty(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXAudioSpectrumBinder+AudioSourceMode")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXAudioSpectrumBinder/AudioSourceMode")]
    enum VFXAudioSpectrumBinder_AudioSourceMode: i32 {
        AudioListener = 1i32,
        AudioSource = 0i32,
    }
}
