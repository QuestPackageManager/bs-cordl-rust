use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ToneMappingExtensions")]
cordl_type! {
    #[il2cpp("", "ToneMappingExtensions", feature = "ToneMappingExtensions")]
    class ToneMappingExtensions: __il::Il2CppObject {
        consts {
            kAcesToneMappingEnabledKeyword: &'static str = "ACES_TONE_MAPPING";
        }
        methods {
            static fn SetShaderKeyword_CommandBuffer1(toneMapping: crate::GlobalNamespace::ToneMapping, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = "SetShaderKeyword";
            static fn SetShaderKeyword_ToneMapping0(toneMapping: crate::GlobalNamespace::ToneMapping) = "SetShaderKeyword";
        }
    }
}
