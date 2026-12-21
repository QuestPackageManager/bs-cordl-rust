use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockLevelEndActions")]
cordl_type! {
    #[il2cpp("", "MockLevelEndActions", feature = "MockLevelEndActions")]
    class MockLevelEndActions: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILevelEndActions,
        }
        fields {
            pub levelFinishedEvent: __il::Gc<crate::System::Action>,
            pub levelFailedEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_levelFailedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_levelFinishedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_levelFailedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_levelFinishedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
