use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainCameraCullingMask")]
cordl_type! {
    #[il2cpp("", "MainCameraCullingMask", feature = "MainCameraCullingMask")]
    class MainCameraCullingMask: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _initData: __il::Gc<crate::GlobalNamespace::MainCameraCullingMask_InitData>,
        }
        types {
            #[cfg(feature = "MainCameraCullingMask+InitData")]
            pub InitData = crate::GlobalNamespace::MainCameraCullingMask_InitData;
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MainCameraCullingMask+InitData")]
cordl_type! {
    #[il2cpp("", "MainCameraCullingMask/InitData", feature = "MainCameraCullingMask+InitData")]
    class MainCameraCullingMask_InitData: __il::Il2CppObject {
        fields {
            pub showDebris: bool,
        }
        methods {
            ctor fn New(showDebris: bool);
            inst fn _ctor(showDebris: bool) = ".ctor";
        }
    }
}
