use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TrackLaneRingsRotationEffect")]
cordl_type! {
    #[il2cpp("", "TrackLaneRingsRotationEffect", feature = "TrackLaneRingsRotationEffect")]
    class TrackLaneRingsRotationEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _trackLaneRingsManager: __il::Gc<crate::GlobalNamespace::TrackLaneRingsManager>,
            pub _startupRotationAngle: f32,
            pub _startupRotationStep: f32,
            pub _startupRotationPropagationSpeed: i32,
            pub _startupRotationFlexySpeed: f32,
            pub _activeRingRotationEffects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::TrackLaneRingsRotationEffect_RingRotationEffect>>>,
            pub _ringRotationEffectsPool: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::TrackLaneRingsRotationEffect_RingRotationEffect>>>,
            pub ringRotationEffectsToDelete: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        }
        types {
            #[cfg(feature = "TrackLaneRingsRotationEffect+RingRotationEffect")]
            pub RingRotationEffect = crate::GlobalNamespace::TrackLaneRingsRotationEffect_RingRotationEffect;
        }
        methods {
            inst fn AddRingRotationEffect(angle: f32, step: f32, propagationSpeed: i32, flexySpeed: f32);
            inst fn Awake();
            inst fn FixedUpdate();
            inst fn GetFirstRingDestinationRotationAngle() -> f32;
            inst fn GetFirstRingRotationAngle() -> f32;
            ctor fn New();
            inst fn RecycleRingRotationEffect(ringRotationEffect: __il::Gc<crate::GlobalNamespace::TrackLaneRingsRotationEffect_RingRotationEffect>);
            inst fn SpawnRingRotationEffect() -> __il::Gc<crate::GlobalNamespace::TrackLaneRingsRotationEffect_RingRotationEffect>;
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TrackLaneRingsRotationEffect+RingRotationEffect")]
cordl_type! {
    #[il2cpp("", "TrackLaneRingsRotationEffect/RingRotationEffect", feature = "TrackLaneRingsRotationEffect+RingRotationEffect")]
    class TrackLaneRingsRotationEffect_RingRotationEffect: __il::Il2CppObject {
        fields {
            pub rotationAngle: f32,
            pub rotationStep: f32,
            pub rotationFlexySpeed: f32,
            pub rotationPropagationSpeed: i32,
            pub progressPos: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
