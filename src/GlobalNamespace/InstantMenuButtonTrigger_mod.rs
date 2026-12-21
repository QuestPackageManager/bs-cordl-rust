use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InstantMenuButtonTrigger")]
cordl_type! {
    #[il2cpp("", "InstantMenuButtonTrigger", feature = "InstantMenuButtonTrigger")]
    class InstantMenuButtonTrigger: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMenuButtonTrigger,
            crate::Zenject::ITickable,
        }
        fields {
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub menuButtonTriggeredEvent: __il::Gc<crate::System::Action>,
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
