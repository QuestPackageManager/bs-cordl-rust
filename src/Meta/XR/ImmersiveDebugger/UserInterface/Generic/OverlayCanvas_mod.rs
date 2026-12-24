use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+OverlayCanvas")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "OverlayCanvas", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+OverlayCanvas")]
    class OverlayCanvas: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _overlay: __il::Gc<crate::GlobalNamespace::OVROverlay>,
            pub _renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _quad: __il::Gc<crate::UnityEngine::Mesh>,
            pub _defaultMat: __il::Gc<crate::UnityEngine::Material>,
            pub _scaleViewport: bool,
            pub _Panel_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::OverlayCanvasPanel>,
        }
        consts {
            MaxTextureSize: i32 = 1600i32;
            MinTextureSize: i32 = 200i32;
            PixelsPerUnit: f32 = 1f32;
        }
        methods {
            static fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ShouldRender(baseCamera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_Panel() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::OverlayCanvasPanel>;
            inst fn set_Panel(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::OverlayCanvasPanel>);
        }
    }
}
