use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRRayHelper")]
cordl_type! {
    #[il2cpp("", "OVRRayHelper", feature = "OVRRayHelper")]
    class OVRRayHelper: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub Renderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub NormalMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub PinchMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub Cursor: __il::Gc<crate::UnityEngine::GameObject>,
            pub CursorFill: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _initialScale: crate::UnityEngine::Vector3,
            pub DefaultLength: f32,
            pub _cursorIntitialSize: crate::UnityEngine::Vector3,
        }
        consts {
            _cursorSelectedScaleFactor: f32 = 0.5f32;
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn UpdatePointerRay(rayData: crate::GlobalNamespace::OVRInputRayData);
            inst fn _ctor() = ".ctor";
        }
    }
}
