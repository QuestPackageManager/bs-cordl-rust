use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundColor")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundColor", feature = "BloomPrePassBackgroundColor")]
    class BloomPrePassBackgroundColor: crate::GlobalNamespace::BloomPrePassNonLightPass, marker = UnityObject {
        fields {
            pub _intensity: f32,
            pub _minAlpha: f32,
            pub _grayscaleFactor: f32,
            pub _shader: __il::Gc<crate::UnityEngine::Shader>,
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            inst fn InitIfNeeded();
            ctor fn New();
            virtual(7) fn Render(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, dest: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, viewMatrix: crate::UnityEngine::Matrix4x4, projectionMatrix: crate::UnityEngine::Matrix4x4);
            inst fn _ctor() = ".ctor";
            inst fn get_bgColor() -> crate::UnityEngine::Color;
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn set_color(value: crate::UnityEngine::Color);
        }
    }
}
