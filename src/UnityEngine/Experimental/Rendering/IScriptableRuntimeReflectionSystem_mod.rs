use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Experimental+Rendering+IScriptableRuntimeReflectionSystem"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "IScriptableRuntimeReflectionSystem", feature = "UnityEngine+Experimental+Rendering+IScriptableRuntimeReflectionSystem")]
    interface IScriptableRuntimeReflectionSystem, contract = IScriptableRuntimeReflectionSystem_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn TickRealtimeProbes() -> bool;
        }
    }
}
