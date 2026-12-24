use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+SpawnOverDistance")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "SpawnOverDistance", feature = "UnityEngine+VFX+SpawnOverDistance")]
    class SpawnOverDistance: crate::UnityEngine::VFX::VFXSpawnerCallbacks, marker = UnityObject {
        fields {
            pub m_OldPosition: crate::UnityEngine::Vector3,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+SpawnOverDistance+InputProperties")]
            pub InputProperties = crate::UnityEngine::VFX::SpawnOverDistance_InputProperties;
        }
        methods {
            ctor fn New();
            inst fn OnPlay(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn OnStop(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn OnUpdate(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+SpawnOverDistance+InputProperties")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "SpawnOverDistance/InputProperties", feature = "UnityEngine+VFX+SpawnOverDistance+InputProperties")]
    class SpawnOverDistance_InputProperties: __il::Il2CppObject {
        fields {
            pub Position: crate::UnityEngine::Vector3,
            pub RatePerUnit: f32,
            pub VelocityThreshold: f32,
            pub ClampToOne: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
