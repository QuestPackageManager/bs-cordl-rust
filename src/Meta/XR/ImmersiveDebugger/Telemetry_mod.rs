use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Telemetry")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "Telemetry", feature = "Meta+XR+ImmersiveDebugger+Telemetry")]
    class Telemetry: __il::Il2CppObject {
        types {
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+Telemetry+AnnotationType")]
            pub AnnotationType = crate::Meta::XR::ImmersiveDebugger::Telemetry_AnnotationType;
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+Telemetry+MarkerId")]
            pub MarkerId = crate::Meta::XR::ImmersiveDebugger::Telemetry_MarkerId;
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+Telemetry+Method")]
            pub Method = crate::Meta::XR::ImmersiveDebugger::Telemetry_Method;
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+Telemetry+State")]
            pub State = crate::Meta::XR::ImmersiveDebugger::Telemetry_State;
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+Telemetry+TelemetryTracker")]
            pub TelemetryTracker = crate::Meta::XR::ImmersiveDebugger::Telemetry_TelemetryTracker;
        }
        methods {
            static fn FetchPanel(controller: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Panel>;
            static fn GetTypeHash(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn IsTypeCustom(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn OnButtonClicked(button: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Button>);
            static fn OnPanelActiveStateChanged(panel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Panel>);
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Telemetry+AnnotationType")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "Telemetry/AnnotationType", feature = "Meta+XR+ImmersiveDebugger+Telemetry+AnnotationType")]
    class Telemetry_AnnotationType: __il::Il2CppObject {
        consts {
            Action: &'static str = "action";
            ActionType: &'static str = "action_type";
            Actions: &'static str = "Actions";
            Gizmos: &'static str = "Gizmos";
            Instances: &'static str = "Instances";
            IsCustom: &'static str = "IsCustom";
            Method: &'static str = "Method";
            Origin: &'static str = "origin";
            OriginType: &'static str = "origin_type";
            Platform: &'static str = "platform";
            State: &'static str = "State";
            Tweaks: &'static str = "Tweaks";
            Type: &'static str = "Type";
            Watches: &'static str = "Watches";
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Telemetry+MarkerId")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "Telemetry/MarkerId", feature = "Meta+XR+ImmersiveDebugger+Telemetry+MarkerId")]
    class Telemetry_MarkerId: __il::Il2CppObject {
        consts {
            ComponentTracked: i32 = 163059554i32;
            FrameUpdate: i32 = 163056655i32;
            PanelClose: i32 = 163059919i32;
            PanelInteraction: i32 = 163058794i32;
            PanelOpen: i32 = 163057243i32;
            Run: i32 = 163061656i32;
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Telemetry+Method")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "Telemetry/Method")]
    enum Telemetry_Method: i32 {
        Attributes = 0i32,
        DebugInspector = 1i32,
        Hierarchy = 2i32,
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Telemetry+State")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "Telemetry/State")]
    enum Telemetry_State: i32 {
        OnDisable = 2i32,
        OnFocusLost = 1i32,
        OnStart = 0i32,
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Telemetry+TelemetryTracker")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "Telemetry/TelemetryTracker", feature = "Meta+XR+ImmersiveDebugger+Telemetry+TelemetryTracker")]
    class Telemetry_TelemetryTracker: __il::Il2CppObject {
        fields {
            pub _method: crate::Meta::XR::ImmersiveDebugger::Telemetry_Method,
            pub _cache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>,
            pub _managers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::IDebugManager>>>,
            pub _runTelemetryMarker: crate::GlobalNamespace::OVRTelemetryMarker,
        }
        methods {
            static fn Init(method: crate::Meta::XR::ImmersiveDebugger::Telemetry_Method, managers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::IDebugManager>>>, cache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>, debugManager: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::DebugManager>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Telemetry_TelemetryTracker>;
            ctor fn New(method: crate::Meta::XR::ImmersiveDebugger::Telemetry_Method, managers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::IDebugManager>>>, cache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>);
            inst fn OnDisable();
            inst fn OnFocusLost();
            inst fn OnStart();
            inst fn SendComponentTracked(state: crate::Meta::XR::ImmersiveDebugger::Telemetry_State);
            inst fn SendStart();
            inst fn _ctor(method: crate::Meta::XR::ImmersiveDebugger::Telemetry_Method, managers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::IDebugManager>>>, cache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>) = ".ctor";
        }
    }
}
