use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRHandTrackingWideMotionModeSample")]
cordl_type! {
    #[il2cpp("", "OVRHandTrackingWideMotionModeSample", feature = "OVRHandTrackingWideMotionModeSample")]
    class OVRHandTrackingWideMotionModeSample: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub fusionToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub leftLinePointer: __il::Gc<crate::UnityEngine::LineRenderer>,
            pub rightLinePointer: __il::Gc<crate::UnityEngine::LineRenderer>,
            pub handLeft: __il::Gc<crate::GlobalNamespace::OVRHand>,
            pub handRight: __il::Gc<crate::GlobalNamespace::OVRHand>,
            pub inputModule: __il::Gc<crate::UnityEngine::EventSystems::OVRInputModule>,
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnFusionToggleChanged(newValue: bool);
            inst fn Update();
            inst fn UpdateLineRenderer();
            inst fn UpdateLineRendererForHand(isLeft: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
