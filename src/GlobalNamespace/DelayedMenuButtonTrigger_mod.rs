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
            pub _pressDuration: f32,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub menuButtonTriggeredEvent: __il::Gc<crate::System::Action>,
            pub _timer: f32,
            pub _waitingForButtonRelease: bool,
        }
        consts {
            kDefaultPauseButtonPressDuration: f32 = 0.75f32;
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
