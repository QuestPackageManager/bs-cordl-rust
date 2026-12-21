use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SynchronizedActionQueue")]
cordl_type! {
    #[il2cpp("", "SynchronizedActionQueue", feature = "SynchronizedActionQueue")]
    class SynchronizedActionQueue: __il::Il2CppObject {
        fields {
            pub _synchronizedActionQueue: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::SynchronizedActionQueue_SynchronizedAction>>,
        }
        types {
            #[cfg(feature = "SynchronizedActionQueue+SynchronizedAction")]
            pub SynchronizedAction = crate::GlobalNamespace::SynchronizedActionQueue_SynchronizedAction;
        }
        methods {
            inst fn Clear();
            inst fn EnqueueAction(_cordl_time: f32, action: __il::Gc<crate::System::Action>);
            ctor fn New();
            inst fn Update(_cordl_time: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SynchronizedActionQueue+SynchronizedAction")]
cordl_type! {
    #[il2cpp("", "SynchronizedActionQueue/SynchronizedAction", feature = "SynchronizedActionQueue+SynchronizedAction")]
    struct SynchronizedActionQueue_SynchronizedAction {
        fields {
            pub _cordl_time: f32,
            pub action: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn _ctor(_cordl_time: f32, action: __il::Gc<crate::System::Action>) = ".ctor";
        }
    }
}
