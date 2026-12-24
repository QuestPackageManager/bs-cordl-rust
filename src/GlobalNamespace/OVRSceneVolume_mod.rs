use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSceneVolume")]
cordl_type! {
    #[il2cpp("", "OVRSceneVolume", feature = "OVRSceneVolume")]
    class OVRSceneVolume: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IOVRSceneComponent,
        }
        fields {
            pub _Width_k__BackingField: f32,
            pub _Height_k__BackingField: f32,
            pub _Depth_k__BackingField: f32,
            pub _Offset_k__BackingField: crate::UnityEngine::Vector3,
            pub _scaleChildren: bool,
            pub _offsetChildren: bool,
            pub _sceneAnchor: __il::Gc<crate::GlobalNamespace::OVRSceneAnchor>,
        }
        methods {
            inst fn Awake();
            inst fn IOVRSceneComponent_Initialize() = "IOVRSceneComponent.Initialize";
            ctor fn New();
            inst fn SetChildOffset();
            inst fn SetChildScale();
            inst fn UpdateTransform();
            inst fn _ctor() = ".ctor";
            inst fn get_Depth() -> f32;
            inst fn get_Dimensions() -> crate::UnityEngine::Vector3;
            inst fn get_Height() -> f32;
            inst fn get_Offset() -> crate::UnityEngine::Vector3;
            inst fn get_OffsetChildren() -> bool;
            inst fn get_ScaleChildren() -> bool;
            inst fn get_Width() -> f32;
            inst fn set_Depth(value: f32);
            inst fn set_Height(value: f32);
            inst fn set_Offset(value: crate::UnityEngine::Vector3);
            inst fn set_OffsetChildren(value: bool);
            inst fn set_ScaleChildren(value: bool);
            inst fn set_Width(value: f32);
        }
    }
}
