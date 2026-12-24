use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VFXController")]
cordl_type! {
    #[il2cpp("", "VFXController", feature = "VFXController")]
    class VFXController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _particleSystems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ParticleSystem>>>,
            pub _animation: __il::Gc<crate::UnityEngine::Animation>,
            pub _deactivateAfterAnimationDuration: bool,
        }
        methods {
            inst fn Awake();
            inst fn MainCoroutine(deactivateAfterDuration: bool, duration: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn Play();
            inst fn _ctor() = ".ctor";
            inst fn get_animation() -> __il::Gc<crate::UnityEngine::Animation>;
            inst fn get_particleSystems() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ParticleSystem>>>;
        }
    }
}
