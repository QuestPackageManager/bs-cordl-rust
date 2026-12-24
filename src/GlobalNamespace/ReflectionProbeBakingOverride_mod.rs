use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ReflectionProbeBakingOverride")]
cordl_type! {
    #[il2cpp("", "ReflectionProbeBakingOverride", feature = "ReflectionProbeBakingOverride")]
    class ReflectionProbeBakingOverride: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _stateHandling: crate::GlobalNamespace::ReflectionProbeBakingOverride_ActiveStateHandling,
            pub _setPosition: bool,
            pub _localPosition: crate::UnityEngine::Vector3,
            pub _setRotation: bool,
            pub _localRotation: crate::UnityEngine::Vector3,
            pub _setScale: bool,
            pub _localScale: crate::UnityEngine::Vector3,
        }
        types {
            #[cfg(feature = "ReflectionProbeBakingOverride+ActiveStateHandling")]
            pub ActiveStateHandling = crate::GlobalNamespace::ReflectionProbeBakingOverride_ActiveStateHandling;
        }
        methods {
            ctor fn New();
            inst fn UpdateForProbeBaking();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ReflectionProbeBakingOverride+ActiveStateHandling")]
cordl_type! {
    #[il2cpp("", "ReflectionProbeBakingOverride/ActiveStateHandling")]
    enum ReflectionProbeBakingOverride_ActiveStateHandling: i32 {
        Disable = 2i32,
        Enable = 1i32,
        LeaveAsIs = 0i32,
    }
}
