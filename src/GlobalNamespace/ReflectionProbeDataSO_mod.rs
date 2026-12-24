use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ReflectionProbeDataSO")]
cordl_type! {
    #[il2cpp("", "ReflectionProbeDataSO", feature = "ReflectionProbeDataSO")]
    class ReflectionProbeDataSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _reflectionProbeCubemap1: __il::Gc<crate::UnityEngine::Cubemap>,
            pub _reflectionProbeCubemap2: __il::Gc<crate::UnityEngine::Cubemap>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_reflectionProbeCubemap1() -> __il::Gc<crate::UnityEngine::Cubemap>;
            inst fn get_reflectionProbeCubemap2() -> __il::Gc<crate::UnityEngine::Cubemap>;
            inst fn set_reflectionProbeCubemap1(value: __il::Gc<crate::UnityEngine::Cubemap>);
            inst fn set_reflectionProbeCubemap2(value: __il::Gc<crate::UnityEngine::Cubemap>);
        }
    }
}
