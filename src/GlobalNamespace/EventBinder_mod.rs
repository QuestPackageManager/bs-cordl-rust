use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EventBinder")]
cordl_type! {
    #[il2cpp("", "EventBinder", feature = "EventBinder")]
    class EventBinder: __il::Il2CppObject {
        fields {
            pub _unsubscribes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Action>>>,
        }
        methods {
            inst fn Bind(subscribe: __il::Gc<crate::System::Action>, unsubscribe: __il::Gc<crate::System::Action>);
            inst fn ClearAllBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
