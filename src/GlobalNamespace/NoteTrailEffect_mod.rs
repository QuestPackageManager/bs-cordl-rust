use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteTrailEffect")]
cordl_type! {
    #[il2cpp("", "NoteTrailEffect", feature = "NoteTrailEffect")]
    class NoteTrailEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _particlesPerFrame: i32,
            pub _maxSpawnDistance: f32,
            pub _noteMovement: __il::Gc<crate::GlobalNamespace::NoteMovement>,
            pub _noteTrailParticleSystem: __il::Gc<crate::GlobalNamespace::NoteTrailParticleSystem>,
        }
        methods {
            inst fn Awake();
            inst fn HandleNoteDidStartJump();
            inst fn HandleNoteMovementDidInit();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
