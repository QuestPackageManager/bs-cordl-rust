use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlickeringNeonSign")]
cordl_type! {
    #[il2cpp("", "FlickeringNeonSign", feature = "FlickeringNeonSign")]
    class FlickeringNeonSign: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _flickeringSprite: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _light: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _particleSystems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ParticleSystem>>>,
            pub _minOnDelay: f32,
            pub _maxOnDelay: f32,
            pub _minOffDelay: f32,
            pub _maxOffDelay: f32,
            pub _spriteOnColor: crate::UnityEngine::Color,
            pub _lightOnColor: crate::UnityEngine::Color,
            pub _onMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _offMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _sparksAudioClips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _sparksAudioClipPicker: __il::Gc<crate::GlobalNamespace::RandomObjectPicker_1<__il::Gc<crate::UnityEngine::AudioClip>>>,
        }
        methods {
            inst fn Awake();
            inst fn FlickeringCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn OnEnable();
            inst fn SetOn(on: bool);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
