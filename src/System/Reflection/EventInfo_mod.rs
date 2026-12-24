use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+EventInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "EventInfo", feature = "System+Reflection+EventInfo")]
    class EventInfo: crate::System::Reflection::MemberInfo, contract = EventInfo_Methods {
        fields {
            pub cached_add_event: __il::Gc<crate::System::Reflection::EventInfo_AddEventAdapter>,
        }
        types {
            #[cfg(feature = "System+Reflection+EventInfo+AddEventAdapter")]
            pub AddEventAdapter = crate::System::Reflection::EventInfo_AddEventAdapter;
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetAddMethod_0() -> __il::Gc<crate::System::Reflection::MethodInfo> = "GetAddMethod";
            abstract(18) fn GetAddMethod__cordl_bool1(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo> = "GetAddMethod";
            static fn GetEventFromHandle(handle: crate::Mono::RuntimeEventHandle, reflectedType: crate::System::RuntimeTypeHandle) -> __il::Gc<crate::System::Reflection::EventInfo>;
            virtual(2) fn GetHashCode() -> i32;
            abstract(20) fn GetRaiseMethod(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn GetRemoveMethod_0() -> __il::Gc<crate::System::Reflection::MethodInfo> = "GetRemoveMethod";
            abstract(19) fn GetRemoveMethod__cordl_bool1(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo> = "GetRemoveMethod";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(21) fn get_EventHandlerType() -> __il::Gc<crate::System::Type>;
            virtual(7) fn get_MemberType() -> crate::System::Reflection::MemberTypes;
            static fn internal_from_handle_type(event_handle: crate::System::IntPtr, type_handle: crate::System::IntPtr) -> __il::Gc<crate::System::Reflection::EventInfo>;
            static fn op_Equality(left: __il::Gc<crate::System::Reflection::EventInfo>, right: __il::Gc<crate::System::Reflection::EventInfo>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::System::Reflection::EventInfo>, right: __il::Gc<crate::System::Reflection::EventInfo>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Reflection+EventInfo+AddEventAdapter")]
cordl_type! {
    #[il2cpp("System.Reflection", "EventInfo/AddEventAdapter", feature = "System+Reflection+EventInfo+AddEventAdapter")]
    class EventInfo_AddEventAdapter: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(_this: __il::Gc<__il::Il2CppObject>, dele: __il::Gc<crate::System::Delegate>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
