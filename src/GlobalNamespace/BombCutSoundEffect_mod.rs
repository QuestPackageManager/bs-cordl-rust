use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BombCutSoundEffect")]
cordl_type! {
    #[il2cpp("", "BombCutSoundEffect", feature = "BombCutSoundEffect")]
    class BombCutSoundEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BombCutSoundEffect>>>,
            pub _saber: __il::Gc<crate::GlobalNamespace::Saber>,
        }
        types {
            #[cfg(feature = "BombCutSoundEffect+Pool")]
            pub Pool = crate::GlobalNamespace::BombCutSoundEffect_Pool;
        }
        methods {
            inst fn Init(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, saber: __il::Gc<crate::GlobalNamespace::Saber>, volume: f32);
            inst fn LateUpdate();
            ctor fn New();
            inst fn StopPlayingAndFinish();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BombCutSoundEffect>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BombCutSoundEffect>>>);
        }
    }
}
#[cfg(feature = "cordl_class_BombCutSoundEffect+Pool")]
cordl_type! {
    #[il2cpp("", "BombCutSoundEffect/Pool", feature = "BombCutSoundEffect+Pool")]
    class BombCutSoundEffect_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::BombCutSoundEffect>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
