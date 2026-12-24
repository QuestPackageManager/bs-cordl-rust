use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSkeletonRenderer")]
cordl_type! {
    #[il2cpp("", "OVRSkeletonRenderer", feature = "OVRSkeletonRenderer")]
    class OVRSkeletonRenderer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _dataProvider: __il::Gc<crate::GlobalNamespace::OVRSkeletonRenderer_IOVRSkeletonRendererDataProvider>,
            pub _confidenceBehavior: crate::GlobalNamespace::OVRSkeletonRenderer_ConfidenceBehavior,
            pub _systemGestureBehavior: crate::GlobalNamespace::OVRSkeletonRenderer_SystemGestureBehavior,
            pub _renderPhysicsCapsules: bool,
            pub _skeletonMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _skeletonDefaultMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _capsuleMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _capsuleDefaultMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _systemGestureMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _systemGestureDefaultMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _boneVisualizations: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSkeletonRenderer_BoneVisualization>>>,
            pub _capsuleVisualizations: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSkeletonRenderer_CapsuleVisualization>>>,
            pub _ovrSkeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>,
            pub _skeletonGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _scale: f32,
            pub _IsInitialized_k__BackingField: bool,
            pub _IsDataValid_k__BackingField: bool,
            pub _IsDataHighConfidence_k__BackingField: bool,
            pub _ShouldUseSystemGestureMaterial_k__BackingField: bool,
        }
        consts {
            LINE_RENDERER_WIDTH: f32 = 0.005f32;
        }
        types {
            #[cfg(feature = "OVRSkeletonRenderer+BoneVisualization")]
            pub BoneVisualization = crate::GlobalNamespace::OVRSkeletonRenderer_BoneVisualization;
            #[cfg(feature = "OVRSkeletonRenderer+CapsuleVisualization")]
            pub CapsuleVisualization = crate::GlobalNamespace::OVRSkeletonRenderer_CapsuleVisualization;
            #[cfg(feature = "OVRSkeletonRenderer+ConfidenceBehavior")]
            pub ConfidenceBehavior = crate::GlobalNamespace::OVRSkeletonRenderer_ConfidenceBehavior;
            #[cfg(feature = "OVRSkeletonRenderer+IOVRSkeletonRendererDataProvider")]
            IOVRSkeletonRendererDataProvider = crate::GlobalNamespace::OVRSkeletonRenderer_IOVRSkeletonRendererDataProvider;
            #[cfg(feature = "OVRSkeletonRenderer+SkeletonRendererData")]
            pub SkeletonRendererData = crate::GlobalNamespace::OVRSkeletonRenderer_SkeletonRendererData;
            #[cfg(feature = "OVRSkeletonRenderer+SystemGestureBehavior")]
            pub SystemGestureBehavior = crate::GlobalNamespace::OVRSkeletonRenderer_SystemGestureBehavior;
        }
        methods {
            inst fn Awake();
            inst fn Initialize();
            ctor fn New();
            inst fn OnDestroy();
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
#[cfg(feature = "cordl_class_OVRSkeletonRenderer+BoneVisualization")]
cordl_type! {
    #[il2cpp("", "OVRSkeletonRenderer/BoneVisualization", feature = "OVRSkeletonRenderer+BoneVisualization")]
    class OVRSkeletonRenderer_BoneVisualization: __il::Il2CppObject {
        fields {
            pub BoneGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub BoneBegin: __il::Gc<crate::UnityEngine::Transform>,
            pub BoneEnd: __il::Gc<crate::UnityEngine::Transform>,
            pub Line: __il::Gc<crate::UnityEngine::LineRenderer>,
            pub RenderMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub SystemGestureMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New(rootGO: __il::Gc<crate::UnityEngine::GameObject>, renderMat: __il::Gc<crate::UnityEngine::Material>, systemGestureMat: __il::Gc<crate::UnityEngine::Material>, scale: f32, begin: __il::Gc<crate::UnityEngine::Transform>, end: __il::Gc<crate::UnityEngine::Transform>);
            inst fn Update(scale: f32, shouldRender: bool, shouldUseSystemGestureMaterial: bool, confidenceBehavior: crate::GlobalNamespace::OVRSkeletonRenderer_ConfidenceBehavior, systemGestureBehavior: crate::GlobalNamespace::OVRSkeletonRenderer_SystemGestureBehavior);
            inst fn _ctor(rootGO: __il::Gc<crate::UnityEngine::GameObject>, renderMat: __il::Gc<crate::UnityEngine::Material>, systemGestureMat: __il::Gc<crate::UnityEngine::Material>, scale: f32, begin: __il::Gc<crate::UnityEngine::Transform>, end: __il::Gc<crate::UnityEngine::Transform>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRSkeletonRenderer+CapsuleVisualization")]
cordl_type! {
    #[il2cpp("", "OVRSkeletonRenderer/CapsuleVisualization", feature = "OVRSkeletonRenderer+CapsuleVisualization")]
    class OVRSkeletonRenderer_CapsuleVisualization: __il::Il2CppObject {
        fields {
            pub CapsuleGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub BoneCapsule: __il::Gc<crate::GlobalNamespace::OVRBoneCapsule>,
            pub capsuleScale: crate::UnityEngine::Vector3,
            pub Renderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub RenderMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub SystemGestureMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New(rootGO: __il::Gc<crate::UnityEngine::GameObject>, renderMat: __il::Gc<crate::UnityEngine::Material>, systemGestureMat: __il::Gc<crate::UnityEngine::Material>, scale: f32, boneCapsule: __il::Gc<crate::GlobalNamespace::OVRBoneCapsule>);
            inst fn Update(scale: f32, shouldRender: bool, shouldUseSystemGestureMaterial: bool, confidenceBehavior: crate::GlobalNamespace::OVRSkeletonRenderer_ConfidenceBehavior, systemGestureBehavior: crate::GlobalNamespace::OVRSkeletonRenderer_SystemGestureBehavior);
            inst fn _ctor(rootGO: __il::Gc<crate::UnityEngine::GameObject>, renderMat: __il::Gc<crate::UnityEngine::Material>, systemGestureMat: __il::Gc<crate::UnityEngine::Material>, scale: f32, boneCapsule: __il::Gc<crate::GlobalNamespace::OVRBoneCapsule>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRSkeletonRenderer+ConfidenceBehavior")]
cordl_type! {
    #[il2cpp("", "OVRSkeletonRenderer/ConfidenceBehavior")]
    enum OVRSkeletonRenderer_ConfidenceBehavior: i32 {
        None = 0i32,
        ToggleRenderer = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRSkeletonRenderer+IOVRSkeletonRendererDataProvider")]
cordl_type! {
    #[il2cpp("", "OVRSkeletonRenderer/IOVRSkeletonRendererDataProvider", feature = "OVRSkeletonRenderer+IOVRSkeletonRendererDataProvider")]
    interface OVRSkeletonRenderer_IOVRSkeletonRendererDataProvider, contract = OVRSkeletonRenderer_IOVRSkeletonRendererDataProvider_Methods {
        methods {
            virtual(0) fn GetSkeletonRendererData() -> crate::GlobalNamespace::OVRSkeletonRenderer_SkeletonRendererData;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSkeletonRenderer+SkeletonRendererData")]
cordl_type! {
    #[il2cpp("", "OVRSkeletonRenderer/SkeletonRendererData", feature = "OVRSkeletonRenderer+SkeletonRendererData")]
    struct OVRSkeletonRenderer_SkeletonRendererData {
        fields {
            pub _RootScale_k__BackingField: f32,
            pub _IsDataValid_k__BackingField: bool,
            pub _IsDataHighConfidence_k__BackingField: bool,
            pub _ShouldUseSystemGestureMaterial_k__BackingField: bool,
        }
        methods {
            inst fn get_IsDataHighConfidence() -> bool;
            inst fn get_IsDataValid() -> bool;
            inst fn get_RootScale() -> f32;
            inst fn get_ShouldUseSystemGestureMaterial() -> bool;
            inst fn set_IsDataHighConfidence(value: bool);
            inst fn set_IsDataValid(value: bool);
            inst fn set_RootScale(value: f32);
            inst fn set_ShouldUseSystemGestureMaterial(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSkeletonRenderer+SystemGestureBehavior")]
cordl_type! {
    #[il2cpp("", "OVRSkeletonRenderer/SystemGestureBehavior")]
    enum OVRSkeletonRenderer_SystemGestureBehavior: i32 {
        None = 0i32,
        SwapMaterial = 1i32,
    }
}
