use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Experimental+EventDebuggerLogCall")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "EventDebuggerLogCall", feature = "UnityEngine+UIElements+Experimental+EventDebuggerLogCall")]
    struct EventDebuggerLogCall, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(callback: __il::Gc<crate::System::Delegate>, evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>) = ".ctor";
        }
    }
}
