use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DefaultUnityXRHapticsHandler")]
cordl_type! {
    #[il2cpp("", "DefaultUnityXRHapticsHandler", feature = "DefaultUnityXRHapticsHandler")]
    class DefaultUnityXRHapticsHandler: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IUnityXRHapticsHandler,
            crate::System::IDisposable,
        }
        fields {
            pub _node: crate::UnityEngine::XR::XRNode,
        }
        methods {
            inst fn Destroy();
            inst fn Dispose();
            ctor fn New(node: crate::UnityEngine::XR::XRNode);
            inst fn StopHaptics();
            inst fn TriggerHapticPulse(strength: f32, duration: f32);
            inst fn _ctor(node: crate::UnityEngine::XR::XRNode) = ".ctor";
        }
    }
}
