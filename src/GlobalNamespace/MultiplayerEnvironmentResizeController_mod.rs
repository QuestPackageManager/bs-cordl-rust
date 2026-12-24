use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerEnvironmentResizeController")]
cordl_type! {
    #[il2cpp("", "MultiplayerEnvironmentResizeController", feature = "MultiplayerEnvironmentResizeController")]
    class MultiplayerEnvironmentResizeController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _platformEnd: __il::Gc<crate::UnityEngine::Transform>,
            pub _resizeData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MultiplayerEnvironmentResizeController_ResizeData>>>,
            pub _centerResizeController: __il::Gc<crate::GlobalNamespace::MultiplayerCenterResizeController>,
            pub _beatmapObjectSpawnCenter: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnCenter>,
            pub resizingDidFinishEvent: __il::Gc<crate::System::Action>,
            pub _isResizingFinished: bool,
            pub _edgeDistanceFromCenterFound: bool,
            pub _spawnCenterDistanceFound: bool,
        }
        types {
            #[cfg(feature = "MultiplayerEnvironmentResizeController+ResizeData")]
            pub ResizeData = crate::GlobalNamespace::MultiplayerEnvironmentResizeController_ResizeData;
            #[cfg(feature = "MultiplayerEnvironmentResizeController+ResizeType")]
            pub ResizeType = crate::GlobalNamespace::MultiplayerEnvironmentResizeController_ResizeType;
        }
        methods {
            inst fn HandleEdgeDistanceFromCenterWasCalculated(edgeDistanceFromCenter: f32);
            inst fn HandleSpawnCenterDistanceWasFound(distance: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Resize();
            inst fn Start();
            inst fn TryResize();
            inst fn _ctor() = ".ctor";
            inst fn add_resizingDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_isResizingFinished() -> bool;
            inst fn remove_resizingDidFinishEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerEnvironmentResizeController+ResizeData")]
cordl_type! {
    #[il2cpp("", "MultiplayerEnvironmentResizeController/ResizeData", feature = "MultiplayerEnvironmentResizeController+ResizeData")]
    class MultiplayerEnvironmentResizeController_ResizeData: __il::Il2CppObject {
        fields {
            pub _resizeType: crate::GlobalNamespace::MultiplayerEnvironmentResizeController_ResizeType,
            pub _offset: f32,
            pub _lights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>>>,
            pub _otherTransforms: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_lights() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>>>;
            inst fn get_offset() -> f32;
            inst fn get_otherTransforms() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_resizeType() -> crate::GlobalNamespace::MultiplayerEnvironmentResizeController_ResizeType;
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerEnvironmentResizeController+ResizeType")]
cordl_type! {
    #[il2cpp("", "MultiplayerEnvironmentResizeController/ResizeType")]
    enum MultiplayerEnvironmentResizeController_ResizeType: i32 {
        Length = 2i32,
        None = 0i32,
        Position = 1i32,
    }
}
