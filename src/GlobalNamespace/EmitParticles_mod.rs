use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EmitParticles")]
cordl_type! {
    #[il2cpp("", "EmitParticles", feature = "EmitParticles")]
    class EmitParticles: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn Emit(count: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
