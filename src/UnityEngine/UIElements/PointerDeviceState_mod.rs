use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerDeviceState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDeviceState", feature = "UnityEngine+UIElements+PointerDeviceState")]
    class PointerDeviceState: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+PointerDeviceState+LocationFlag")]
            pub LocationFlag = crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag;
            #[cfg(feature = "UnityEngine+UIElements+PointerDeviceState+PointerLocation")]
            pub PointerLocation = crate::UnityEngine::UIElements::PointerDeviceState_PointerLocation;
            #[cfg(feature = "UnityEngine+UIElements+PointerDeviceState+RuntimePointerState")]
            pub RuntimePointerState = crate::UnityEngine::UIElements::PointerDeviceState_RuntimePointerState;
            #[cfg(feature = "UnityEngine+UIElements+PointerDeviceState+ScreenPointerState")]
            pub ScreenPointerState = crate::UnityEngine::UIElements::PointerDeviceState_ScreenPointerState;
            #[cfg(feature = "UnityEngine+UIElements+PointerDeviceState+TrackedPointerState")]
            pub TrackedPointerState = crate::UnityEngine::UIElements::PointerDeviceState_TrackedPointerState;
        }
        methods {
            static fn GetCameraWithSoftPointerCapture(pointerId: i32) -> __il::Gc<crate::UnityEngine::Camera>;
            static fn GetPanel(pointerId: i32, contextType: crate::UnityEngine::UIElements::ContextType) -> __il::Gc<crate::UnityEngine::UIElements::IPanel>;
            static fn GetPlayerPanelWithSoftPointerCapture(pointerId: i32) -> __il::Gc<crate::UnityEngine::UIElements::RuntimePanel>;
            static fn GetPointerDeltaPosition(pointerId: i32, contextType: crate::UnityEngine::UIElements::ContextType, newPosition: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn GetPointerPosition(pointerId: i32, contextType: crate::UnityEngine::UIElements::ContextType) -> crate::UnityEngine::Vector3;
            static fn GetPressedButtons(pointerId: i32) -> i32;
            static fn GetScreenPointerState(pointerId: i32, createIfNull: bool) -> __il::Gc<crate::UnityEngine::UIElements::PointerDeviceState_ScreenPointerState>;
            static fn GetTrackedState(pointerId: i32, createIfNull: bool) -> __il::Gc<crate::UnityEngine::UIElements::PointerDeviceState_TrackedPointerState>;
            static fn GetWorldSpaceDocumentWithSoftPointerCapture(pointerId: i32) -> __il::Gc<crate::UnityEngine::UIElements::UIDocument>;
            static fn HasAdditionalPressedButtons(pointerId: i32, exceptButtonId: i32) -> bool;
            static fn HasFlagFast(flagSet: crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag, flag: crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag) -> bool;
            static fn HasLocationFlag(pointerId: i32, contextType: crate::UnityEngine::UIElements::ContextType, flag: crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag) -> bool;
            static fn PressButton(pointerId: i32, buttonId: i32);
            static fn ReleaseAllButtons(pointerId: i32);
            static fn ReleaseButton(pointerId: i32, buttonId: i32);
            static fn RemoveDocumentData(document: __il::Gc<crate::UnityEngine::UIElements::UIDocument>);
            static fn RemovePanelData(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            static fn RemoveTrackedState(pointerId: i32);
            static fn SavePointerPosition(pointerId: i32, position: crate::UnityEngine::Vector3, panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, contextType: crate::UnityEngine::UIElements::ContextType);
            static fn SetElementWithSoftPointerCapture(pointerId: i32, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, camera: __il::Gc<crate::UnityEngine::Camera>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerDeviceState+LocationFlag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDeviceState/LocationFlag")]
    enum PointerDeviceState_LocationFlag: i32 {
        None = 0i32,
        OutsidePanel = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerDeviceState+PointerLocation")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDeviceState/PointerLocation", feature = "UnityEngine+UIElements+PointerDeviceState+PointerLocation")]
    struct PointerDeviceState_PointerLocation {
        fields {
            pub _Position_k__BackingField: crate::UnityEngine::Vector3,
            pub _Panel_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IPanel>,
            pub _Flags_k__BackingField: crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag,
        }
        methods {
            inst fn SetLocation(position: crate::UnityEngine::Vector3, panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn get_Flags() -> crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag;
            inst fn get_Panel() -> __il::Gc<crate::UnityEngine::UIElements::IPanel>;
            inst fn get_Position() -> crate::UnityEngine::Vector3;
            inst fn set_Flags(value: crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag);
            inst fn set_Panel(value: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn set_Position(value: crate::UnityEngine::Vector3);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerDeviceState+RuntimePointerState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDeviceState/RuntimePointerState", feature = "UnityEngine+UIElements+PointerDeviceState+RuntimePointerState")]
    class PointerDeviceState_RuntimePointerState: __il::Il2CppObject {
        fields {
            pub hit: crate::UnityEngine::UIElements::PointerDeviceState_RuntimePointerState_RaycastHit,
            pub updateFrameCount: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+PointerDeviceState+RuntimePointerState+RaycastHit")]
            pub RaycastHit = crate::UnityEngine::UIElements::PointerDeviceState_RuntimePointerState_RaycastHit;
        }
        methods {
            ctor fn New();
            virtual(4) fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+PointerDeviceState+RuntimePointerState+RaycastHit"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDeviceState/RuntimePointerState/RaycastHit", feature = "UnityEngine+UIElements+PointerDeviceState+RuntimePointerState+RaycastHit")]
    struct PointerDeviceState_RuntimePointerState_RaycastHit {
        fields {
            pub distance: f32,
            pub collider: __il::Gc<crate::UnityEngine::Collider>,
            pub document: __il::Gc<crate::UnityEngine::UIElements::UIDocument>,
            pub element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerDeviceState+ScreenPointerState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDeviceState/ScreenPointerState", feature = "UnityEngine+UIElements+PointerDeviceState+ScreenPointerState")]
    class PointerDeviceState_ScreenPointerState: crate::UnityEngine::UIElements::PointerDeviceState_RuntimePointerState, fields_at = 0x34 {
        fields {
            pub mousePosition: crate::UnityEngine::Vector2,
            pub targetDisplay: crate::System::Nullable_1<i32>,
        }
        methods {
            ctor fn New();
            virtual(4) fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerDeviceState+TrackedPointerState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDeviceState/TrackedPointerState", feature = "UnityEngine+UIElements+PointerDeviceState+TrackedPointerState")]
    class PointerDeviceState_TrackedPointerState: crate::UnityEngine::UIElements::PointerDeviceState_RuntimePointerState, fields_at = 0x34 {
        fields {
            pub worldPosition: crate::UnityEngine::Vector3,
            pub worldOrientation: crate::UnityEngine::Quaternion,
            pub maxDistance: f32,
        }
        methods {
            ctor fn New();
            virtual(4) fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_worldRay() -> crate::UnityEngine::Ray;
        }
    }
}
