use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnableEmmisionOnVisible")]
cordl_type! {
    #[il2cpp("", "EnableEmmisionOnVisible", feature = "EnableEmmisionOnVisible")]
    class EnableEmmisionOnVisible: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _particleSystems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ParticleSystem>>>,
            pub _emmisionModules: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_EmissionModule>>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnBecameInvisible();
            inst fn OnBecameVisible();
            inst fn _ctor() = ".ctor";
        }
    }
}
