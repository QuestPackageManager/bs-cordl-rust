use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+IncrementStripIndexOnStart")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "IncrementStripIndexOnStart", feature = "UnityEngine+VFX+IncrementStripIndexOnStart")]
    class IncrementStripIndexOnStart: crate::UnityEngine::VFX::VFXSpawnerCallbacks, marker = UnityObject {
        fields {
            pub m_Index: u32,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+IncrementStripIndexOnStart+InputProperties")]
            pub InputProperties = crate::UnityEngine::VFX::IncrementStripIndexOnStart_InputProperties;
        }
        methods {
            ctor fn New();
            virtual(4) fn OnPlay(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            virtual(6) fn OnStop(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            virtual(5) fn OnUpdate(state: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>, vfxValues: __il::Gc<crate::UnityEngine::VFX::VFXExpressionValues>, vfxComponent: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+IncrementStripIndexOnStart+InputProperties")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "IncrementStripIndexOnStart/InputProperties", feature = "UnityEngine+VFX+IncrementStripIndexOnStart+InputProperties")]
    class IncrementStripIndexOnStart_InputProperties: __il::Il2CppObject {
        fields {
            pub StripMaxCount: u32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
