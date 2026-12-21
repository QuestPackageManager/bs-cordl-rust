use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Experimental+EventDebuggerLogIMGUICall")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "EventDebuggerLogIMGUICall", feature = "UnityEngine+UIElements+Experimental+EventDebuggerLogIMGUICall")]
    struct EventDebuggerLogIMGUICall, default = zeroed {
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
