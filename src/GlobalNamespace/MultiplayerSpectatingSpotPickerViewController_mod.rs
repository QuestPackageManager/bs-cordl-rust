use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerSpectatingSpotPickerViewController")]
cordl_type! {
    #[il2cpp("", "MultiplayerSpectatingSpotPickerViewController", feature = "MultiplayerSpectatingSpotPickerViewController")]
    class MultiplayerSpectatingSpotPickerViewController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _stepValuePicker: __il::Gc<crate::GlobalNamespace::StepValuePicker>,
            pub _spectatorController: __il::Gc<crate::GlobalNamespace::MultiplayerSpectatorController>,
        }
        methods {
            inst fn HandleDecButtonWasPressed();
            inst fn HandleIncButtonWasPressed();
            inst fn HandleSpectatingSpotDidChangeEvent(spectatingSpot: __il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RefreshSpectatingSpotName();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
