use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundNonLightRendererCore")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundNonLightRendererCore", feature = "BloomPrePassBackgroundNonLightRendererCore")]
    class BloomPrePassBackgroundNonLightRendererCore: crate::GlobalNamespace::BloomPrePassNonLightPass, contract = BloomPrePassBackgroundNonLightRendererCore_Methods, marker = UnityObject {
        fields {
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _keepDefaultRendering: bool,
            pub _useCustomMaterial: bool,
            pub _customMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _useCustomPropertyBlock: bool,
            pub _customPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        }
        methods {
            virtual(10) fn Awake();
            virtual(9) fn InitIfNeeded();
            ctor fn New();
            virtual(7) fn Render(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, dest: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, viewMatrix: crate::UnityEngine::Matrix4x4, projectionMatrix: crate::UnityEngine::Matrix4x4);
            inst fn SetCustomPropertyBlock(bloomPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>);
            inst fn _ctor() = ".ctor";
            inst fn get_customMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            abstract(8) fn get_renderer() -> __il::Gc<crate::UnityEngine::Renderer>;
            inst fn get_useCustomMaterial() -> bool;
        }
    }
}
