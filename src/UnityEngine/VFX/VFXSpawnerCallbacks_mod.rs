use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXSpawnerCallbacks")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXSpawnerCallbacks", feature = "UnityEngine+VFX+VFXSpawnerCallbacks")]
    class VFXSpawnerCallbacks: crate::UnityEngine::ScriptableObject {
        methods {
            ctor fn New();
            virtual(4) fn OnPlay(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            virtual(6) fn OnStop(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            virtual(5) fn OnUpdate(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
        }
    }
}
