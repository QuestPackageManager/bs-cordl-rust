use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BlueNoiseDitheringUpdater")]
cordl_type! {
    #[il2cpp("", "BlueNoiseDitheringUpdater", feature = "BlueNoiseDitheringUpdater")]
    class BlueNoiseDitheringUpdater: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _blueNoiseDithering: __il::Gc<crate::GlobalNamespace::BlueNoiseDithering>,
            pub _randomValueToShader: __il::Gc<crate::GlobalNamespace::RandomValueToShader>,
        }
        methods {
            inst fn HandleCameraPreRender(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn Init(random: __il::Gc<crate::GlobalNamespace::IRandom>);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
