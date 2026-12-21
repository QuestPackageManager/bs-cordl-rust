use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PseudoHDREncoding")]
cordl_type! {
    #[il2cpp("", "PseudoHDREncoding", feature = "PseudoHDREncoding")]
    class PseudoHDREncoding: __il::Il2CppObject {
        consts {
            kPseudoHDREncodingShaderName: &'static str = "Hidden/PseudoHDREncoding";
        }
        methods {
            static fn CreatePseudoHDREncodedTexture(src: __il::Gc<crate::UnityEngine::RenderTexture>, intensityScale: f32) -> __il::Gc<crate::UnityEngine::RenderTexture>;
        }
    }
}
