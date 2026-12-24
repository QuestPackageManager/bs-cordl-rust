use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+LoopAndDelay")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "LoopAndDelay", feature = "UnityEngine+VFX+LoopAndDelay")]
    class LoopAndDelay: crate::UnityEngine::VFX::VFXSpawnerCallbacks, marker = UnityObject {
        fields {
            pub m_LoopMaxCount: i32,
            pub m_LoopCurrentIndex: i32,
            pub m_WaitingForTotalTime: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+LoopAndDelay+InputProperties")]
            pub InputProperties = crate::UnityEngine::VFX::LoopAndDelay_InputProperties;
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
#[cfg(feature = "cordl_class_UnityEngine+VFX+LoopAndDelay+InputProperties")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "LoopAndDelay/InputProperties", feature = "UnityEngine+VFX+LoopAndDelay+InputProperties")]
    class LoopAndDelay_InputProperties: __il::Il2CppObject {
        fields {
            pub LoopCount: i32,
            pub LoopDuration: f32,
            pub Delay: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
