use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRGazePointer")]
cordl_type! {
    #[il2cpp("", "OVRGazePointer", feature = "OVRGazePointer")]
    class OVRGazePointer: crate::GlobalNamespace::OVRCursor, marker = UnityObject {
        fields {
            pub gazeIcon: __il::Gc<crate::UnityEngine::Transform>,
            pub hideByDefault: bool,
            pub showTimeoutPeriod: f32,
            pub hideTimeoutPeriod: f32,
            pub dimOnHideRequest: bool,
            pub depthScaleMultiplier: f32,
            pub matchNormalOnPhysicsColliders: bool,
            pub rayTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _hidden_k__BackingField: bool,
            pub _currentScale_k__BackingField: f32,
            pub depth: f32,
            pub hideUntilTime: f32,
            pub positionSetsThisFrame: i32,
            pub lastShowRequestTime: f32,
            pub lastHideRequestTime: f32,
            pub progressIndicator: __il::Gc<crate::GlobalNamespace::OVRProgressIndicator>,
        }
        methods {
            inst fn Awake();
            inst fn Hide();
            inst fn LateUpdate();
            ctor fn New();
            inst fn RequestHide();
            inst fn RequestShow();
            virtual(4) fn SetCursorRay(ray: __il::Gc<crate::UnityEngine::Transform>);
            virtual(5) fn SetCursorStartDest(_cordl__: crate::UnityEngine::Vector3, pos: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3);
            inst fn Show();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_SelectionProgress() -> f32;
            inst fn get_currentScale() -> f32;
            inst fn get_hidden() -> bool;
            static fn get_instance() -> __il::Gc<crate::GlobalNamespace::OVRGazePointer>;
            inst fn get_visibilityStrength() -> f32;
            inst fn set_SelectionProgress(value: f32);
            inst fn set_currentScale(value: f32);
            inst fn set_hidden(value: bool);
        }
    }
}
