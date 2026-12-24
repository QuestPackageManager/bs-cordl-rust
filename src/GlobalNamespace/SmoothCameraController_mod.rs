use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SmoothCameraController")]
cordl_type! {
    #[il2cpp("", "SmoothCameraController", feature = "SmoothCameraController")]
    class SmoothCameraController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _smoothCamera: __il::Gc<crate::GlobalNamespace::SmoothCamera>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _isOverriddenByExternalCamera: bool,
        }
        methods {
            inst fn ActivateSmoothCameraIfNeeded();
            inst fn HandleDidActivate();
            inst fn HandleDidDeactivate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetOverrideWithExternalCamera(isOverridden: bool);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
