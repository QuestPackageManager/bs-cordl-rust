use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRPlatformEventsDebugger")]
cordl_type! {
    #[il2cpp("", "VRPlatformEventsDebugger", feature = "VRPlatformEventsDebugger")]
    class VRPlatformEventsDebugger: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IVerboseLogger,
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleHMDMounted();
            inst fn HandleHMDUnmounted();
            inst fn HandleInputFocusWasCaptured();
            inst fn HandleInputFocusWasReleased();
            inst fn HandleVRFocusWasCaptured();
            inst fn HandleVRFocusWasReleased();
            inst fn Initialize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_loggerPrefix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
