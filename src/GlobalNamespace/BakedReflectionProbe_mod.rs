use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BakedReflectionProbe")]
cordl_type! {
    #[il2cpp("", "BakedReflectionProbe", feature = "BakedReflectionProbe")]
    class BakedReflectionProbe: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _resolutionBeforeDownsample: i32,
            pub _downsampleByHalfCount: i32,
            pub _size: crate::UnityEngine::Vector3,
            pub _offset: crate::UnityEngine::Vector3,
            pub _reflectionProbeData: __il::Gc<crate::GlobalNamespace::ReflectionProbeDataSO>,
            pub _blackCubemap: __il::Gc<crate::UnityEngine::Cubemap>,
        }
        methods {
            ctor fn New();
            inst fn SendDataToShaders();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_downsampleByHalfCount() -> i32;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_reflectionProbeData() -> __il::Gc<crate::GlobalNamespace::ReflectionProbeDataSO>;
            inst fn get_resolutionBeforeDownsample() -> i32;
            inst fn set_reflectionProbeData(value: __il::Gc<crate::GlobalNamespace::ReflectionProbeDataSO>);
        }
    }
}
