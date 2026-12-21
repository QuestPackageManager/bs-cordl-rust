use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Experimental+EventDebuggerLogExecuteDefaultAction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "EventDebuggerLogExecuteDefaultAction", feature = "UnityEngine+UIElements+Experimental+EventDebuggerLogExecuteDefaultAction")]
    struct EventDebuggerLogExecuteDefaultAction, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>) = ".ctor";
        }
    }
}
