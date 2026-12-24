use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+DebugManager")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "DebugManager", feature = "Meta+XR+ImmersiveDebugger+Manager+DebugManager")]
    class DebugManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub OnFocusLostAction: __il::Gc<crate::System::Action>,
            pub OnDisableAction: __il::Gc<crate::System::Action>,
            pub OnUpdateAction: __il::Gc<crate::System::Action>,
            pub CustomShouldRetrieveInstanceCondition: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::DebugManager_ShouldRetrieveInstanceDelegate>,
            pub InstanceCache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>,
            pub SubDebugManagers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::IDebugManager>>>,
            pub ShouldRetrieveInstances: bool,
            pub _lastRetrievedTime: f32,
            pub _frameUpdateRecorder: __il::Gc<crate::GlobalNamespace::OVRSampledEventSender>,
            pub _UiPanel_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IDebugUIPanel>,
        }
        consts {
            RetrievalIntervalInSec: f32 = 1f32;
        }
        types {
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+Manager+DebugManager+ShouldRetrieveInstanceDelegate")]
            pub ShouldRetrieveInstanceDelegate = crate::Meta::XR::ImmersiveDebugger::Manager::DebugManager_ShouldRetrieveInstanceDelegate;
        }
        methods {
            inst fn Awake();
            static fn Init();
            virtual(4) fn InitSubManagers();
            ctor fn New();
            inst fn OnApplicationFocus(hasFocus: bool);
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn ProcessLoadedTypeBySubManagers(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn RegisterManager<TManagerType>();
            inst fn RegisterTypesFromInspectedData();
            inst fn RetrieveInstancesIfNeeded();
            inst fn Start();
            inst fn UnregisterInspector(handle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle);
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_CustomShouldRetrieveInstanceCondition(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::DebugManager_ShouldRetrieveInstanceDelegate>);
            inst fn add_OnDisableAction(value: __il::Gc<crate::System::Action>);
            inst fn add_OnFocusLostAction(value: __il::Gc<crate::System::Action>);
            static fn add_OnReady(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::DebugManager>>>);
            inst fn add_OnUpdateAction(value: __il::Gc<crate::System::Action>);
            static fn get_Instance() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::DebugManager>;
            inst fn get_UiPanel() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IDebugUIPanel>;
            inst fn remove_CustomShouldRetrieveInstanceCondition(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::DebugManager_ShouldRetrieveInstanceDelegate>);
            inst fn remove_OnDisableAction(value: __il::Gc<crate::System::Action>);
            inst fn remove_OnFocusLostAction(value: __il::Gc<crate::System::Action>);
            static fn remove_OnReady(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::DebugManager>>>);
            inst fn remove_OnUpdateAction(value: __il::Gc<crate::System::Action>);
            static fn set_Instance(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::DebugManager>);
            inst fn set_UiPanel(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IDebugUIPanel>);
        }
    }
}
#[cfg(
    feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+DebugManager+ShouldRetrieveInstanceDelegate"
)]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "DebugManager/ShouldRetrieveInstanceDelegate", feature = "Meta+XR+ImmersiveDebugger+Manager+DebugManager+ShouldRetrieveInstanceDelegate")]
    class DebugManager_ShouldRetrieveInstanceDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
