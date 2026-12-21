use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DelayedMenuButtonTrigger")]
cordl_type! {
    #[il2cpp("", "DelayedMenuButtonTrigger", feature = "DelayedMenuButtonTrigger")]
    class DelayedMenuButtonTrigger: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMenuButtonTrigger,
            crate::Zenject::ITickable,
        }
        fields {
            pub menuButtonTriggeredEvent: __il::Gc<crate::System::Action>,
            pub _pressDuration: f32,
            pub _timer: f32,
            pub _waitingForButtonRelease: bool,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
        }
        methods {
            ctor fn New();
            inst fn Tick();
            inst fn _ctor() = ".ctor";
            inst fn add_menuButtonTriggeredEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_menuButtonTriggeredEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
