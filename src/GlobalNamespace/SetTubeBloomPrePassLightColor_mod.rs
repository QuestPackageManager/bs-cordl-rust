use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetTubeBloomPrePassLightColor")]
cordl_type! {
    #[il2cpp("", "SetTubeBloomPrePassLightColor", feature = "SetTubeBloomPrePassLightColor")]
    class SetTubeBloomPrePassLightColor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _color: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _tubeLights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>>>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
