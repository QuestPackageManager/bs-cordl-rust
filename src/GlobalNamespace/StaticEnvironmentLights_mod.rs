use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StaticEnvironmentLights")]
cordl_type! {
    #[il2cpp("", "StaticEnvironmentLights", feature = "StaticEnvironmentLights")]
    class StaticEnvironmentLights: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightColors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub _materials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
