use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ParticleSystemEmitEventEffect")]
cordl_type! {
    #[il2cpp("", "ParticleSystemEmitEventEffect", feature = "ParticleSystemEmitEventEffect")]
    class ParticleSystemEmitEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _beatmapEvent: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _particleSystemParentTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _particleSystemMaxSpawnedSystems: i32,
            pub _environmentContext: crate::GlobalNamespace::EnvironmentContext,
            pub _diContainer: __il::Gc<crate::Zenject::DiContainer>,
            pub _particleSystemEmitBehavior: __il::Gc<crate::GlobalNamespace::ParticleSystemEmitEventEffect_ParticleSystemEmitBehavior>,
        }
        types {
            #[cfg(feature = "ParticleSystemEmitEventEffect+BeatmapEditorParticleSystemEmitBehavior")]
            pub BeatmapEditorParticleSystemEmitBehavior = crate::GlobalNamespace::ParticleSystemEmitEventEffect_BeatmapEditorParticleSystemEmitBehavior;
            #[cfg(feature = "ParticleSystemEmitEventEffect+GameplayParticleSystemEmitBehavior")]
            pub GameplayParticleSystemEmitBehavior = crate::GlobalNamespace::ParticleSystemEmitEventEffect_GameplayParticleSystemEmitBehavior;
            #[cfg(feature = "ParticleSystemEmitEventEffect+ParticleSystemEmitBehavior")]
            pub ParticleSystemEmitBehavior = crate::GlobalNamespace::ParticleSystemEmitEventEffect_ParticleSystemEmitBehavior;
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_ParticleSystemEmitEventEffect+BeatmapEditorParticleSystemEmitBehavior"
)]
cordl_type! {
    #[il2cpp("", "ParticleSystemEmitEventEffect/BeatmapEditorParticleSystemEmitBehavior", feature = "ParticleSystemEmitEventEffect+BeatmapEditorParticleSystemEmitBehavior")]
    class ParticleSystemEmitEventEffect_BeatmapEditorParticleSystemEmitBehavior: crate::GlobalNamespace::ParticleSystemEmitEventEffect_ParticleSystemEmitBehavior {
        implements {
            crate::Zenject::ITickable,
        }
        fields {
            pub _tickableManager: __il::Gc<crate::Zenject::TickableManager>,
        }
        methods {
            virtual(5) fn Dispose();
            ctor fn New(beatmapEvent: crate::GlobalNamespace::BasicBeatmapEventType, particleSystemParentTransform: __il::Gc<crate::UnityEngine::Transform>, particleSystemMaxSpawnedSystems: i32, audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, particleSystemEventControllerPool: __il::Gc<crate::GlobalNamespace::ParticleSystemEventController_Pool>, tickableManager: __il::Gc<crate::Zenject::TickableManager>);
            inst fn Tick();
            inst fn _ctor(beatmapEvent: crate::GlobalNamespace::BasicBeatmapEventType, particleSystemParentTransform: __il::Gc<crate::UnityEngine::Transform>, particleSystemMaxSpawnedSystems: i32, audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, particleSystemEventControllerPool: __il::Gc<crate::GlobalNamespace::ParticleSystemEventController_Pool>, tickableManager: __il::Gc<crate::Zenject::TickableManager>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ParticleSystemEmitEventEffect+GameplayParticleSystemEmitBehavior")]
cordl_type! {
    #[il2cpp("", "ParticleSystemEmitEventEffect/GameplayParticleSystemEmitBehavior", feature = "ParticleSystemEmitEventEffect+GameplayParticleSystemEmitBehavior")]
    class ParticleSystemEmitEventEffect_GameplayParticleSystemEmitBehavior: crate::GlobalNamespace::ParticleSystemEmitEventEffect_ParticleSystemEmitBehavior {
        fields {
            pub _pauseController: __il::Gc<crate::GlobalNamespace::PauseController>,
            pub _songSpeedData: __il::Gc<crate::GlobalNamespace::SongSpeedData>,
        }
        methods {
            virtual(5) fn Dispose();
            virtual(6) fn EmitParticles(startTime: f32) -> __il::Gc<crate::GlobalNamespace::ParticleSystemEventController>;
            inst fn HandlePauseControllerDidPause();
            inst fn HandlePauseControllerDidResume();
            ctor fn New(beatmapEvent: crate::GlobalNamespace::BasicBeatmapEventType, particleSystemParentTransform: __il::Gc<crate::UnityEngine::Transform>, particleSystemMaxSpawnedSystems: i32, audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, particleSystemEventControllerPool: __il::Gc<crate::GlobalNamespace::ParticleSystemEventController_Pool>, pauseController: __il::Gc<crate::GlobalNamespace::PauseController>, songSpeedData: __il::Gc<crate::GlobalNamespace::SongSpeedData>);
            inst fn _ctor(beatmapEvent: crate::GlobalNamespace::BasicBeatmapEventType, particleSystemParentTransform: __il::Gc<crate::UnityEngine::Transform>, particleSystemMaxSpawnedSystems: i32, audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, particleSystemEventControllerPool: __il::Gc<crate::GlobalNamespace::ParticleSystemEventController_Pool>, pauseController: __il::Gc<crate::GlobalNamespace::PauseController>, songSpeedData: __il::Gc<crate::GlobalNamespace::SongSpeedData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ParticleSystemEmitEventEffect+ParticleSystemEmitBehavior")]
cordl_type! {
    #[il2cpp("", "ParticleSystemEmitEventEffect/ParticleSystemEmitBehavior", feature = "ParticleSystemEmitEventEffect+ParticleSystemEmitBehavior")]
    class ParticleSystemEmitEventEffect_ParticleSystemEmitBehavior: __il::Il2CppObject, contract = ParticleSystemEmitEventEffect_ParticleSystemEmitBehavior_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _particleSystemEventControllerPoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::ParticleSystemEventController>>>,
            pub _particleSystemParentTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _particleSystemMaxSpawnedSystems: i32,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            virtual(5) fn Dispose();
            virtual(6) fn EmitParticles(startTime: f32) -> __il::Gc<crate::GlobalNamespace::ParticleSystemEventController>;
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New(beatmapEvent: crate::GlobalNamespace::BasicBeatmapEventType, particleSystemParentTransform: __il::Gc<crate::UnityEngine::Transform>, particleSystemMaxSpawnedSystems: i32, audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, particleSystemEventControllerPool: __il::Gc<crate::GlobalNamespace::ParticleSystemEventController_Pool>);
            inst fn _ctor(beatmapEvent: crate::GlobalNamespace::BasicBeatmapEventType, particleSystemParentTransform: __il::Gc<crate::UnityEngine::Transform>, particleSystemMaxSpawnedSystems: i32, audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, particleSystemEventControllerPool: __il::Gc<crate::GlobalNamespace::ParticleSystemEventController_Pool>) = ".ctor";
        }
    }
}
