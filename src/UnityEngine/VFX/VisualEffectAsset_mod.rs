use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectAsset", feature = "UnityEngine+VFX+VisualEffectAsset")]
    class VisualEffectAsset: crate::UnityEngine::VFX::VisualEffectObject, marker = UnityObject {
        consts {
            PlayEventName: &'static str = "OnPlay";
            StopEventName: &'static str = "OnStop";
        }
        methods {
            inst fn GetExposedSpace(nameID: i32) -> crate::UnityEngine::VFX::VFXSpace;
            static fn GetExposedSpace_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> crate::UnityEngine::VFX::VFXSpace;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
