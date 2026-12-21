use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LayerMask")]
cordl_type! {
    #[il2cpp("UnityEngine", "LayerMask", feature = "UnityEngine+LayerMask")]
    struct LayerMask {
        fields {
            pub m_Mask: i32,
        }
        methods {
            static fn GetMask(layerNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> i32;
            static fn NameToLayer(layerName: __il::Gc<__il::Il2CppString>) -> i32;
            static fn NameToLayer_Injected(layerName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            inst fn get_value() -> i32;
            static fn op_Implicit_LayerMask0(mask: crate::UnityEngine::LayerMask) -> i32 = "op_Implicit";
            static fn op_Implicit_i32_1(intVal: i32) -> crate::UnityEngine::LayerMask = "op_Implicit";
            inst fn set_value(value: i32);
        }
    }
}
