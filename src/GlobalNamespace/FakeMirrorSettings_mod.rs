use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FakeMirrorSettings")]
cordl_type! {
    #[il2cpp("", "FakeMirrorSettings", feature = "FakeMirrorSettings")]
    class FakeMirrorSettings: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _fakeMirrorTransparency: f32,
            pub _useVertexDistortion: bool,
            pub _vertexDistortionNoiseScale: f32,
            pub _vertexDistortionStrength: f32,
            pub _vertexDistortionDirectionality: crate::UnityEngine::Vector3,
            pub _vertexDistortionZposMultiplier: f32,
        }
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn SetGlobalParameters();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_fakeMirrorTransparency() -> f32;
            inst fn set_fakeMirrorTransparency(value: f32);
        }
    }
}
