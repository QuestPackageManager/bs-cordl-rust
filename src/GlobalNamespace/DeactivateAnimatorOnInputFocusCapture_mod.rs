use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DeactivateAnimatorOnInputFocusCapture")]
cordl_type! {
    #[il2cpp("", "DeactivateAnimatorOnInputFocusCapture", feature = "DeactivateAnimatorOnInputFocusCapture")]
    class DeactivateAnimatorOnInputFocusCapture: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _animator: __il::Gc<crate::UnityEngine::Animator>,
            pub _systemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub _wasEnabled: bool,
        }
        methods {
            inst fn HandleSystemStateChange(eventType: crate::GlobalNamespace::XRSystemEventType);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
