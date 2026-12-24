use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FireworkItemController")]
cordl_type! {
    #[il2cpp("", "FireworkItemController", feature = "FireworkItemController")]
    class FireworkItemController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _particleSystems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FireworkItemController_FireworkItemParticleSystem>>>,
            pub _lights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>>>,
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _lightFlashDuration: f32,
            pub _lightIntensityCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _lightIntensityMultiplier: f32,
            pub _randomizeColor: bool,
            pub _lightsColor: crate::UnityEngine::Color,
            pub _lightsColorGradient: __il::Gc<crate::UnityEngine::Gradient>,
            pub _randomizeSpeed: bool,
            pub _minSpeedMultiplier: f32,
            pub _maxSpeedMultiplier: f32,
            pub _explosionClips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _randomAudioPicker: __il::Gc<crate::GlobalNamespace::RandomObjectPicker_1<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _directionalLight: __il::Gc<crate::GlobalNamespace::DirectionalLight>,
            pub _directionalLightIntensity: f32,
            pub _initialized: bool,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::FireworkItemController>>>,
        }
        types {
            #[cfg(feature = "FireworkItemController+FireworkItemParticleSystem")]
            pub FireworkItemParticleSystem = crate::GlobalNamespace::FireworkItemController_FireworkItemParticleSystem;
            #[cfg(feature = "FireworkItemController+Pool")]
            pub Pool = crate::GlobalNamespace::FireworkItemController_Pool;
        }
        methods {
            inst fn Awake();
            inst fn Fire();
            inst fn FireCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn InitializeParticleSystem();
            ctor fn New();
            inst fn OnDisable();
            inst fn PlayExplosionSound();
            inst fn SetLightsColor(intensity: f32);
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::FireworkItemController>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::FireworkItemController>>>);
            inst fn set_directionalLight(value: __il::Gc<crate::GlobalNamespace::DirectionalLight>);
            inst fn set_directionalLightIntensity(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_FireworkItemController+FireworkItemParticleSystem")]
cordl_type! {
    #[il2cpp("", "FireworkItemController/FireworkItemParticleSystem", feature = "FireworkItemController+FireworkItemParticleSystem")]
    class FireworkItemController_FireworkItemParticleSystem: __il::Il2CppObject {
        fields {
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _isSubemitter: bool,
            pub _useMainColor: bool,
            pub _useOwnGradient: bool,
            pub _particleColorGradient: __il::Gc<crate::UnityEngine::Gradient>,
            pub _randomizeSpeed: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FireworkItemController+Pool")]
cordl_type! {
    #[il2cpp("", "FireworkItemController/Pool", feature = "FireworkItemController+Pool")]
    class FireworkItemController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::FireworkItemController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
