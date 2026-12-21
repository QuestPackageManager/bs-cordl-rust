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
            static fn GetDefinedRenderingLayerCount() -> i32;
            static fn GetDefinedRenderingLayerNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetDefinedRenderingLayersCombinedMaskValue() -> u32;
            static fn GetRenderingLayerCount() -> i32;
            static fn RenderingLayerToName(layer: i32) -> __il::Gc<__il::Il2CppString>;
            static fn RenderingLayerToName_Injected(layer: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_defaultRenderingLayerMask() -> crate::UnityEngine::RenderingLayerMask;
            static fn op_Implicit_RenderingLayerMask0(mask: crate::UnityEngine::RenderingLayerMask) -> u32 = "op_Implicit";
            static fn op_Implicit_RenderingLayerMask2(mask: crate::UnityEngine::RenderingLayerMask) -> i32 = "op_Implicit";
            static fn op_Implicit_i32_3(intVal: i32) -> crate::UnityEngine::RenderingLayerMask = "op_Implicit";
            static fn op_Implicit_u32_1(intVal: u32) -> crate::UnityEngine::RenderingLayerMask = "op_Implicit";
        }
    }
}
