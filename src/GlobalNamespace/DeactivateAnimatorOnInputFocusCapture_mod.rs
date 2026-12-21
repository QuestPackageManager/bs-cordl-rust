use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DeactivateAnimatorOnInputFocusCapture")]
cordl_type! {
    #[il2cpp("", "DeactivateAnimatorOnInputFocusCapture", feature = "DeactivateAnimatorOnInputFocusCapture")]
    class DeactivateAnimatorOnInputFocusCapture: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _animator: __il::Gc<crate::UnityEngine::Animator>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _wasEnabled: bool,
        }
        methods {
            inst fn HandleInputFocusCaptured();
            inst fn HandleInputFocusReleased();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
