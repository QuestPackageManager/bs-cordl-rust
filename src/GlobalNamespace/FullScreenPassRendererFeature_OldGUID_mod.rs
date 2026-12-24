use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FullScreenPassRendererFeature_OldGUID")]
cordl_type! {
    #[il2cpp("", "FullScreenPassRendererFeature_OldGUID", feature = "FullScreenPassRendererFeature_OldGUID")]
    class FullScreenPassRendererFeature_OldGUID: crate::UnityEngine::Rendering::Universal::FullScreenPassRendererFeature, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn _ctor() = ".ctor";
        }
    }
}
