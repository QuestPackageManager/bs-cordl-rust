use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RuntimeInitializeOnLoadMethodAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "RuntimeInitializeOnLoadMethodAttribute", feature = "UnityEngine+RuntimeInitializeOnLoadMethodAttribute")]
    class RuntimeInitializeOnLoadMethodAttribute: crate::UnityEngine::Scripting::PreserveAttribute {
        fields {
            pub m_LoadType: crate::UnityEngine::RuntimeInitializeLoadType,
        }
        methods {
            ctor fn New_0();
            ctor fn New_RuntimeInitializeLoadType1(loadType: crate::UnityEngine::RuntimeInitializeLoadType);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_RuntimeInitializeLoadType1(loadType: crate::UnityEngine::RuntimeInitializeLoadType) = ".ctor";
            inst fn set_loadType(value: crate::UnityEngine::RuntimeInitializeLoadType);
        }
    }
}
