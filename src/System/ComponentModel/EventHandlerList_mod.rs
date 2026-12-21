use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+EventHandlerList")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "EventHandlerList", feature = "System+ComponentModel+EventHandlerList")]
    class EventHandlerList: __il::Il2CppObject {
        fields {
            pub _head: __il::Gc<crate::System::ComponentModel::EventHandlerList_ListEntry>,
            pub _parent: __il::Gc<crate::System::ComponentModel::Component>,
        }
        types {
            #[cfg(feature = "System+ComponentModel+EventHandlerList+ListEntry")]
            pub ListEntry = crate::System::ComponentModel::EventHandlerList_ListEntry;
        }
        methods {
            inst fn Find(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::EventHandlerList_ListEntry>;
            inst fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Delegate>;
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+EventHandlerList+ListEntry")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "EventHandlerList/ListEntry", feature = "System+ComponentModel+EventHandlerList+ListEntry")]
    class EventHandlerList_ListEntry: __il::Il2CppObject {
        fields {
            pub _next: __il::Gc<crate::System::ComponentModel::EventHandlerList_ListEntry>,
            pub _key: __il::Gc<__il::Il2CppObject>,
            pub _handler: __il::Gc<crate::System::Delegate>,
        }
    }
}
