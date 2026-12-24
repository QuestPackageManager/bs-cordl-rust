use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ParticleSystemEventController")]
cordl_type! {
    #[il2cpp("", "ParticleSystemEventController", feature = "ParticleSystemEventController")]
    class ParticleSystemEventController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _particleSystemFullDuration: f32,
            pub _startTime_k__BackingField: f32,
        }
        consts {
            kMaxSimDelta: f32 = 0.033333335f32;
        }
        types {
            #[cfg(feature = "ParticleSystemEventController+Pool")]
            pub Pool = crate::GlobalNamespace::ParticleSystemEventController_Pool;
        }
        methods {
            inst fn Init(startTime: f32);
            inst fn InitSpeed(simulationSpeedMultiplier: f32);
            inst fn ManualUpdate(_cordl_time: f32, deltaTime: f32);
            ctor fn New();
            inst fn Pause();
            inst fn Play();
            inst fn Stop();
            inst fn _ctor() = ".ctor";
            inst fn get_endTime() -> f32;
            inst fn get_startTime() -> f32;
            inst fn set_startTime(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_ParticleSystemEventController+Pool")]
cordl_type! {
    #[il2cpp("", "ParticleSystemEventController/Pool", feature = "ParticleSystemEventController+Pool")]
    class ParticleSystemEventController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::ParticleSystemEventController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
