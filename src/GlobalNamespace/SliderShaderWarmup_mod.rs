use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderShaderWarmup")]
cordl_type! {
    #[il2cpp("", "SliderShaderWarmup", feature = "SliderShaderWarmup")]
    class SliderShaderWarmup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _sliderMeshController: __il::Gc<crate::GlobalNamespace::SliderMeshController>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
