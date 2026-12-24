use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMeshRenderer")]
cordl_type! {
    #[il2cpp("", "OVRMeshRenderer", feature = "OVRMeshRenderer")]
    class OVRMeshRenderer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _dataProvider: __il::Gc<crate::GlobalNamespace::OVRMeshRenderer_IOVRMeshRendererDataProvider>,
            pub _ovrMesh: __il::Gc<crate::GlobalNamespace::OVRMesh>,
            pub _ovrSkeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>,
            pub _confidenceBehavior: crate::GlobalNamespace::OVRMeshRenderer_ConfidenceBehavior,
            pub _systemGestureBehavior: crate::GlobalNamespace::OVRMeshRenderer_SystemGestureBehavior,
            pub _systemGestureMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _originalMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _skinnedMeshRenderer: __il::Gc<crate::UnityEngine::SkinnedMeshRenderer>,
            pub _IsInitialized_k__BackingField: bool,
            pub _IsDataValid_k__BackingField: bool,
            pub _IsDataHighConfidence_k__BackingField: bool,
            pub _ShouldUseSystemGestureMaterial_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "OVRMeshRenderer+ConfidenceBehavior")]
            pub ConfidenceBehavior = crate::GlobalNamespace::OVRMeshRenderer_ConfidenceBehavior;
            #[cfg(feature = "OVRMeshRenderer+IOVRMeshRendererDataProvider")]
            IOVRMeshRendererDataProvider = crate::GlobalNamespace::OVRMeshRenderer_IOVRMeshRendererDataProvider;
            #[cfg(feature = "OVRMeshRenderer+MeshRendererData")]
            pub MeshRendererData = crate::GlobalNamespace::OVRMeshRenderer_MeshRendererData;
            #[cfg(feature = "OVRMeshRenderer+SystemGestureBehavior")]
            pub SystemGestureBehavior = crate::GlobalNamespace::OVRMeshRenderer_SystemGestureBehavior;
        }
        methods {
            inst fn Awake();
            inst fn ForceRebind();
            inst fn Initialize();
            ctor fn New();
            inst fn ShouldInitialize() -> bool;
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_IsDataHighConfidence() -> bool;
            inst fn get_IsDataValid() -> bool;
            inst fn get_IsInitialized() -> bool;
            inst fn get_ShouldUseSystemGestureMaterial() -> bool;
            inst fn set_IsDataHighConfidence(value: bool);
            inst fn set_IsDataValid(value: bool);
            inst fn set_IsInitialized(value: bool);
            inst fn set_ShouldUseSystemGestureMaterial(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRMeshRenderer+ConfidenceBehavior")]
cordl_type! {
    #[il2cpp("", "OVRMeshRenderer/ConfidenceBehavior")]
    enum OVRMeshRenderer_ConfidenceBehavior: i32 {
        None = 0i32,
        ToggleRenderer = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRMeshRenderer+IOVRMeshRendererDataProvider")]
cordl_type! {
    #[il2cpp("", "OVRMeshRenderer/IOVRMeshRendererDataProvider", feature = "OVRMeshRenderer+IOVRMeshRendererDataProvider")]
    interface OVRMeshRenderer_IOVRMeshRendererDataProvider, contract = OVRMeshRenderer_IOVRMeshRendererDataProvider_Methods {
        methods {
            virtual(0) fn GetMeshRendererData() -> crate::GlobalNamespace::OVRMeshRenderer_MeshRendererData;
        }
    }
}
#[cfg(feature = "cordl_class_OVRMeshRenderer+MeshRendererData")]
cordl_type! {
    #[il2cpp("", "OVRMeshRenderer/MeshRendererData", feature = "OVRMeshRenderer+MeshRendererData")]
    struct OVRMeshRenderer_MeshRendererData {
        fields {
            pub _IsDataValid_k__BackingField: bool,
            pub _IsDataHighConfidence_k__BackingField: bool,
            pub _ShouldUseSystemGestureMaterial_k__BackingField: bool,
        }
        methods {
            inst fn get_IsDataHighConfidence() -> bool;
            inst fn get_IsDataValid() -> bool;
            inst fn get_ShouldUseSystemGestureMaterial() -> bool;
            inst fn set_IsDataHighConfidence(value: bool);
            inst fn set_IsDataValid(value: bool);
            inst fn set_ShouldUseSystemGestureMaterial(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRMeshRenderer+SystemGestureBehavior")]
cordl_type! {
    #[il2cpp("", "OVRMeshRenderer/SystemGestureBehavior")]
    enum OVRMeshRenderer_SystemGestureBehavior: i32 {
        None = 0i32,
        SwapMaterial = 1i32,
    }
}
