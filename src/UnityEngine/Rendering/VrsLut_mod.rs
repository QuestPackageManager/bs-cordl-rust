use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VrsLut")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VrsLut", feature = "UnityEngine+Rendering+VrsLut")]
    class VrsLut: __il::Il2CppObject {
        fields {
            pub m_Data: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
        }
        consts {
            Rate1x: u32 = 0u32;
            Rate2x: u32 = 1u32;
            Rate4x: u32 = 2u32;
        }
        methods {
            inst fn CreateBuffer(forVisualization: bool) -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            static fn CreateDefault() -> __il::Gc<crate::UnityEngine::Rendering::VrsLut>;
            inst fn EncodeShadingRate(x: u32, y: u32) -> u32;
            inst fn MapFragmentShadingRateToBinary(fs: crate::UnityEngine::Rendering::ShadingRateFragmentSize) -> u32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Item(fragmentSize: crate::UnityEngine::Rendering::ShadingRateFragmentSize) -> crate::UnityEngine::Color;
            inst fn set_Item(fragmentSize: crate::UnityEngine::Rendering::ShadingRateFragmentSize, value: crate::UnityEngine::Color);
        }
    }
}
