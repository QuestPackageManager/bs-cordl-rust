use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchRendererGroupGlobals")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchRendererGroupGlobals", feature = "UnityEngine+Rendering+BatchRendererGroupGlobals")]
    struct BatchRendererGroupGlobals {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::BatchRendererGroupGlobals>,
        }
        fields {
            pub ProbesOcclusion: crate::UnityEngine::Vector4,
            pub SpecCube0_HDR: crate::UnityEngine::Vector4,
            pub SpecCube1_HDR: crate::UnityEngine::Vector4,
            pub SHCoefficients: crate::UnityEngine::Rendering::SHCoefficients,
        }
        consts {
            kGlobalsPropertyName: &'static str = "unity_DOTSInstanceGlobalValues";
        }
        methods {
            inst fn Equals_BatchRendererGroupGlobals0(other: crate::UnityEngine::Rendering::BatchRendererGroupGlobals) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn get_Default() -> crate::UnityEngine::Rendering::BatchRendererGroupGlobals;
            static fn op_Equality(left: crate::UnityEngine::Rendering::BatchRendererGroupGlobals, right: crate::UnityEngine::Rendering::BatchRendererGroupGlobals) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::Rendering::BatchRendererGroupGlobals, right: crate::UnityEngine::Rendering::BatchRendererGroupGlobals) -> bool;
        }
    }
}
