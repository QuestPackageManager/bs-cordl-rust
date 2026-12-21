use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MainCameraScreenRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MainCameraScreenRaycaster", feature = "UnityEngine+UIElements+MainCameraScreenRaycaster")]
    class MainCameraScreenRaycaster: crate::UnityEngine::UIElements::CameraScreenRaycaster {
        fields {
            pub singleCameraArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>,
        }
        methods {
            ctor fn New();
            inst fn ResolveCamera();
            virtual(6) fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
