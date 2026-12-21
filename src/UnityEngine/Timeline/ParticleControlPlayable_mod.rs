use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ParticleControlPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ParticleControlPlayable", feature = "UnityEngine+Timeline+ParticleControlPlayable")]
    class ParticleControlPlayable: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub m_LastPlayableTime: f32,
            pub m_LastParticleTime: f32,
            pub m_RandomSeed: u32,
            pub _particleSystem_k__BackingField: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        consts {
            kUnsetTime: f32 = 340282350000000000000000000000000000000f32;
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, component: __il::Gc<crate::UnityEngine::ParticleSystem>, randomSeed: u32) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::ParticleControlPlayable>>;
            inst fn Initialize(ps: __il::Gc<crate::UnityEngine::ParticleSystem>, randomSeed: u32);
            ctor fn New();
            virtual(18) fn OnBehaviourPause(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(17) fn OnBehaviourPlay(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(19) fn PrepareFrame(playable: crate::UnityEngine::Playables::Playable, data: crate::UnityEngine::Playables::FrameData);
            static fn SetRandomSeed(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>, randomSeed: u32);
            inst fn Simulate(_cordl_time: f32, restart: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_particleSystem() -> __il::Gc<crate::UnityEngine::ParticleSystem>;
            inst fn set_particleSystem(value: __il::Gc<crate::UnityEngine::ParticleSystem>);
        }
    }
}
