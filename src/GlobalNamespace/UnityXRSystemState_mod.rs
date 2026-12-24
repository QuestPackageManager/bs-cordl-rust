use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityXRSystemState")]
cordl_type! {
    #[il2cpp("", "UnityXRSystemState", feature = "UnityXRSystemState")]
    class UnityXRSystemState: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IXRSystemState,
        }
        fields {
            pub _onChangeStateEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::XRSystemEventType>>,
            pub _userPresence: bool,
            pub _hasInputFocus: bool,
            pub _hasVrFocus_k__BackingField: bool,
        }
        methods {
            inst fn AddListener(listener: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::XRSystemEventType>>, initialStateChecks: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::XRSystemEventType>>);
            inst fn Awake();
            inst fn HandleRemovedXRNode(state: crate::UnityEngine::XR::XRNodeState);
            static fn InvokeStateChangeEventIfFocusEventsAreEnabled(action: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::XRSystemEventType>>, eventType: crate::GlobalNamespace::XRSystemEventType);
            inst fn IsAppFocusCurrentlyLost() -> bool;
            inst fn IsCurrentStateMatchingEvent(eventType: crate::GlobalNamespace::XRSystemEventType) -> bool;
            ctor fn New();
            inst fn OnApplicationPause(pauseStatus: bool);
            inst fn RefreshControllersReference();
            inst fn RemoveListener(listener: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::XRSystemEventType>>);
            inst fn SetInputFocus(newInputFocus: bool);
            inst fn SetUserPresence(newUserPresence: bool);
            inst fn Start();
            inst fn Update();
            inst fn UpdateUserPresence();
            inst fn _ctor() = ".ctor";
            inst fn add__onChangeStateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::XRSystemEventType>>);
            inst fn get_hasHmdMounted() -> bool;
            inst fn get_hasInputFocus() -> bool;
            inst fn get_hasVrFocus() -> bool;
            inst fn remove__onChangeStateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::XRSystemEventType>>);
            inst fn set_hasVrFocus(value: bool);
        }
    }
}
