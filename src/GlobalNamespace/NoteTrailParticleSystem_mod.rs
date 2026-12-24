use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteTrailParticleSystem")]
cordl_type! {
    #[il2cpp("", "NoteTrailParticleSystem", feature = "NoteTrailParticleSystem")]
    class NoteTrailParticleSystem: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _emitParams: crate::UnityEngine::ParticleSystem_EmitParams,
        }
        methods {
            inst fn Awake();
            inst fn Emit(startPos: crate::UnityEngine::Vector3, endPos: crate::UnityEngine::Vector3, count: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
