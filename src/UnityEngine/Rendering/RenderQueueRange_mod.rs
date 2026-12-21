use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderQueueRange")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderQueueRange", feature = "UnityEngine+Rendering+RenderQueueRange")]
    struct RenderQueueRange {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::RenderQueueRange>,
        }
        fields {
            pub m_LowerBound: i32,
            pub m_UpperBound: i32,
        }
        consts {
            k_MaximumBound: i32 = 5000i32;
            k_MinimumBound: i32 = 0i32;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RenderQueueRange0(other: crate::UnityEngine::Rendering::RenderQueueRange) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn get_all() -> crate::UnityEngine::Rendering::RenderQueueRange;
            inst fn get_lowerBound() -> i32;
            static fn get_opaque() -> crate::UnityEngine::Rendering::RenderQueueRange;
            static fn get_transparent() -> crate::UnityEngine::Rendering::RenderQueueRange;
            inst fn get_upperBound() -> i32;
            static fn op_Equality(left: crate::UnityEngine::Rendering::RenderQueueRange, right: crate::UnityEngine::Rendering::RenderQueueRange) -> bool;
        }
    }
}
