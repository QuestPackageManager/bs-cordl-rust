use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DeprecationMessage")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DeprecationMessage", feature = "UnityEngine+Rendering+Universal+DeprecationMessage")]
    struct DeprecationMessage, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        consts {
            CompatibilityScriptingAPIHidden: &'static str = "This rendering path is for Compatibility Mode only which has been deprecated and hidden behind URP_COMPATIBILITY_MODE define. This will do nothing.";
        }
    }
}
