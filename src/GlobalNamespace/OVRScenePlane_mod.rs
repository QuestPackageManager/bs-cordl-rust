use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRScenePlane")]
cordl_type! {
    #[il2cpp("", "OVRScenePlane", feature = "OVRScenePlane")]
    class OVRScenePlane: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IOVRSceneComponent,
        }
        fields {
            pub _Width_k__BackingField: f32,
            pub _Height_k__BackingField: f32,
            pub _Offset_k__BackingField: crate::UnityEngine::Vector2,
            pub _scaleChildren: bool,
            pub _offsetChildren: bool,
            pub _jobHandle: crate::System::Nullable_1<crate::Unity::Jobs::JobHandle>,
            pub _previousBoundary: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>,
            pub _boundaryLength: crate::Unity::Collections::NativeArray_1<i32>,
            pub _boundaryBuffer: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>,
            pub _boundaryRequested: bool,
            pub _sceneAnchor: __il::Gc<crate::GlobalNamespace::OVRSceneAnchor>,
            pub _boundary: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector2>>,
        }
        types {
            #[cfg(feature = "OVRScenePlane+GetBoundaryJob")]
            pub GetBoundaryJob = crate::GlobalNamespace::OVRScenePlane_GetBoundaryJob;
            #[cfg(feature = "OVRScenePlane+GetBoundaryLengthJob")]
            pub GetBoundaryLengthJob = crate::GlobalNamespace::OVRScenePlane_GetBoundaryLengthJob;
        }
        methods {
            inst fn Awake();
            inst fn IOVRSceneComponent_Initialize() = "IOVRSceneComponent.Initialize";
            ctor fn New();
            inst fn OnDisable();
            inst fn RequestBoundary();
            inst fn ScheduleGetLengthJob();
            inst fn SetChildOffset();
            inst fn SetChildScale();
            inst fn Start();
            inst fn Update();
            inst fn UpdateTransform();
            inst fn _ctor() = ".ctor";
            inst fn get_Boundary() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::UnityEngine::Vector2>>;
            inst fn get_Dimensions() -> crate::UnityEngine::Vector2;
            inst fn get_Height() -> f32;
            inst fn get_Offset() -> crate::UnityEngine::Vector2;
            inst fn get_OffsetChildren() -> bool;
            inst fn get_ScaleChildren() -> bool;
            inst fn get_Width() -> f32;
            inst fn set_Height(value: f32);
            inst fn set_Offset(value: crate::UnityEngine::Vector2);
            inst fn set_OffsetChildren(value: bool);
            inst fn set_ScaleChildren(value: bool);
            inst fn set_Width(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRScenePlane+GetBoundaryJob")]
cordl_type! {
    #[il2cpp("", "OVRScenePlane/GetBoundaryJob", feature = "OVRScenePlane+GetBoundaryJob")]
    struct OVRScenePlane_GetBoundaryJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Space: crate::GlobalNamespace::OVRSpace,
            pub Boundary: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>,
            pub PreviousBoundary: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>,
        }
        methods {
            inst fn Execute();
            inst fn HasBoundaryChanged() -> bool;
            static fn SetNaN(array: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRScenePlane+GetBoundaryLengthJob")]
cordl_type! {
    #[il2cpp("", "OVRScenePlane/GetBoundaryLengthJob", feature = "OVRScenePlane+GetBoundaryLengthJob")]
    struct OVRScenePlane_GetBoundaryLengthJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Space: crate::GlobalNamespace::OVRSpace,
            pub Length: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
