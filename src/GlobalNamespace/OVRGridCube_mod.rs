use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRGridCube")]
cordl_type! {
    #[il2cpp("", "OVRGridCube", feature = "OVRGridCube")]
    class OVRGridCube: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub GridKey: crate::UnityEngine::KeyCode,
            pub CubeGrid: __il::Gc<crate::UnityEngine::GameObject>,
            pub CubeGridOn: bool,
            pub CubeSwitchColorOld: bool,
            pub CubeSwitchColor: bool,
            pub gridSizeX: i32,
            pub gridSizeY: i32,
            pub gridSizeZ: i32,
            pub gridScale: f32,
            pub cubeScale: f32,
            pub CameraController: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
        }
        methods {
            inst fn CreateCubeGrid();
            inst fn CubeGridSwitchColor(CubeSwitchColor: bool);
            ctor fn New();
            inst fn SetOVRCameraController(cameraController: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::OVRCameraRig>>);
            inst fn Update();
            inst fn UpdateCubeGrid();
            inst fn _ctor() = ".ctor";
        }
    }
}
