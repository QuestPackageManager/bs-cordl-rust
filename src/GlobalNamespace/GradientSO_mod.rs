use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GradientSO")]
cordl_type! {
    #[il2cpp("", "GradientSO", feature = "GradientSO")]
    class GradientSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _gradient: __il::Gc<crate::UnityEngine::Gradient>,
        }
        methods {
            ctor fn New();
            inst fn SetGradient(gradient: __il::Gc<crate::UnityEngine::Gradient>);
            inst fn _ctor() = ".ctor";
            inst fn get_gradient() -> __il::Gc<crate::UnityEngine::Gradient>;
            static fn op_Implicit(gradientSo: __il::Gc<crate::GlobalNamespace::GradientSO>) -> __il::Gc<crate::UnityEngine::Gradient>;
        }
    }
}
