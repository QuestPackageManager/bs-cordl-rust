use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RenderingLayerMask")]
cordl_type! {
    #[il2cpp("UnityEngine", "RenderingLayerMask", feature = "UnityEngine+RenderingLayerMask")]
    struct RenderingLayerMask {
        fields {
            pub m_Bits: u32,
        }
        consts {
            maxRenderingLayerSize: i32 = 32i32;
        }
        methods {
            static fn GetDefinedRenderingLayerNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetDefinedRenderingLayersCombinedMaskValue() -> u32;
            static fn GetRenderingLayerCount() -> i32;
            static fn NameToRenderingLayer(layerName: __il::Gc<__il::Il2CppString>) -> i32;
            static fn NameToRenderingLayer_Injected(layerName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            static fn op_Implicit(mask: crate::UnityEngine::RenderingLayerMask) -> u32;
        }
    }
}
