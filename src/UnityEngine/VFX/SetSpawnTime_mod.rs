use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+SetSpawnTime")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "SetSpawnTime", feature = "UnityEngine+VFX+SetSpawnTime")]
    class SetSpawnTime: crate::UnityEngine::VFX::VFXSpawnerCallbacks, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn OnPlay(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn OnStop(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn OnUpdate(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
        }
    }
}
