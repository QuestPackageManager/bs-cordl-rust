use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BlueNoiseDithering")]
cordl_type! {
    #[il2cpp("", "BlueNoiseDithering", feature = "BlueNoiseDithering")]
    class BlueNoiseDithering: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _noiseTexture: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            ctor fn New();
            inst fn SetBlueNoiseShaderParams(cameraPixelWidth: i32, cameraPixelHeight: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
