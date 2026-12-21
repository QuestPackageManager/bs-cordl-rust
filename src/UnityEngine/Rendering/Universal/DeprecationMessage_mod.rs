use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DeprecationMessage")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DeprecationMessage", feature = "UnityEngine+Rendering+Universal+DeprecationMessage")]
    struct DeprecationMessage, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        consts {
            CompatibilityScriptingAPIConsoleWarning: &'static str = "The project currently uses the compatibility mode where the Render Graph API is disabled. Support for this mode will be removed in future Unity versions. Migrate existing ScriptableRenderPasses to the new RenderGraph API. After the migration, disable the compatibility mode in Edit > Projects Settings > Graphics > Render Graph.";
            CompatibilityScriptingAPIObsolete: &'static str = "This rendering path is for compatibility mode only (when Render Graph is disabled). Use Render Graph API instead.";
        }
    }
}
