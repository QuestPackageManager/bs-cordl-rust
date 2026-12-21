use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RTHandleStaticHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RTHandleStaticHelpers", feature = "UnityEngine+Rendering+RTHandleStaticHelpers")]
    struct RTHandleStaticHelpers, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn SetRTHandleStaticWrapper(rtId: crate::UnityEngine::Rendering::RenderTargetIdentifier);
            static fn SetRTHandleUserManagedWrapper(rtWrapper: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>, rtId: crate::UnityEngine::Rendering::RenderTargetIdentifier);
        }
    }
}
