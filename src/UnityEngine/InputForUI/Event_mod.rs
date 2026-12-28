use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+Event")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "Event", feature = "UnityEngine+InputForUI+Event")]
    struct Event, default = zeroed {
        implements {
            crate::UnityEngine::InputForUI::IEventProperties,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<144, u64>,
        }
        accessors {
            safe fn _type, set__type: crate::UnityEngine::InputForUI::Event_Type = 0x0;
            safe fn _managedEvent, set__managedEvent: __il::Gc<__il::Il2CppObject> = 0x8;
            unsafe fn _keyEvent, set__keyEvent: crate::UnityEngine::InputForUI::KeyEvent = 0x10;
            unsafe fn _pointerEvent, set__pointerEvent: crate::UnityEngine::InputForUI::PointerEvent = 0x10;
            unsafe fn _textInputEvent, set__textInputEvent: crate::UnityEngine::InputForUI::TextInputEvent = 0x10;
            unsafe fn _commandEvent, set__commandEvent: crate::UnityEngine::InputForUI::CommandEvent = 0x10;
            unsafe fn _navigationEvent, set__navigationEvent: crate::UnityEngine::InputForUI::NavigationEvent = 0x10;
        }
        types {
            #[cfg(feature = "UnityEngine+InputForUI+Event+IMapFn_1")]
            IMapFn_1<TOutputType> = crate::UnityEngine::InputForUI::Event_IMapFn_1<TOutputType>;
            #[cfg(feature = "UnityEngine+InputForUI+Event+MapAsEventModifiers")]
            pub MapAsEventModifiers = crate::UnityEngine::InputForUI::Event_MapAsEventModifiers;
            #[cfg(feature = "UnityEngine+InputForUI+Event+MapAsEventSource")]
            pub MapAsEventSource = crate::UnityEngine::InputForUI::Event_MapAsEventSource;
            #[cfg(feature = "UnityEngine+InputForUI+Event+MapAsObject")]
            pub MapAsObject = crate::UnityEngine::InputForUI::Event_MapAsObject;
            #[cfg(feature = "UnityEngine+InputForUI+Event+Type")]
            pub Type = crate::UnityEngine::InputForUI::Event_Type;
        }
        methods {
            static fn CompareType(a: crate::UnityEngine::InputForUI::Event, b: crate::UnityEngine::InputForUI::Event) -> i32;
            inst fn Ensure(t: crate::UnityEngine::InputForUI::Event_Type);
            static fn From_CommandEvent4(commandEvent: crate::UnityEngine::InputForUI::CommandEvent) -> crate::UnityEngine::InputForUI::Event = "From";
            static fn From_IMECompositionEvent3(imeCompositionEvent: crate::UnityEngine::InputForUI::IMECompositionEvent) -> crate::UnityEngine::InputForUI::Event = "From";
            static fn From_KeyEvent0(keyEvent: crate::UnityEngine::InputForUI::KeyEvent) -> crate::UnityEngine::InputForUI::Event = "From";
            static fn From_NavigationEvent5(navigationEvent: crate::UnityEngine::InputForUI::NavigationEvent) -> crate::UnityEngine::InputForUI::Event = "From";
            static fn From_PointerEvent1(pointerEvent: crate::UnityEngine::InputForUI::PointerEvent) -> crate::UnityEngine::InputForUI::Event = "From";
            static fn From_TextInputEvent2(textInputEvent: crate::UnityEngine::InputForUI::TextInputEvent) -> crate::UnityEngine::InputForUI::Event = "From";
            inst fn Map_1<TOutputType, TMapType>() -> TOutputType = "Map";
            inst fn Map_TMapType0<TOutputType, TMapType>(_cordl_fn: TMapType) -> TOutputType = "Map";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_asCommandEvent() -> crate::UnityEngine::InputForUI::CommandEvent;
            inst fn get_asIMECompositionEvent() -> crate::UnityEngine::InputForUI::IMECompositionEvent;
            inst fn get_asKeyEvent() -> crate::UnityEngine::InputForUI::KeyEvent;
            inst fn get_asNavigationEvent() -> crate::UnityEngine::InputForUI::NavigationEvent;
            inst fn get_asObject() -> __il::Gc<crate::UnityEngine::InputForUI::IEventProperties>;
            inst fn get_asPointerEvent() -> crate::UnityEngine::InputForUI::PointerEvent;
            inst fn get_asTextInputEvent() -> crate::UnityEngine::InputForUI::TextInputEvent;
            inst fn get_eventModifiers() -> crate::UnityEngine::InputForUI::EventModifiers;
            inst fn get_eventSource() -> crate::UnityEngine::InputForUI::EventSource;
            inst fn get_type() -> crate::UnityEngine::InputForUI::Event_Type;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+Event+IMapFn_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "Event/IMapFn`1", feature = "UnityEngine+InputForUI+Event+IMapFn_1")]
    interface Event_IMapFn_1<TOutputType>, contract = Event_IMapFn_1_Methods {
        methods {
            virtual(0) fn Map<TEventType>(ev: __il::ByRefMut<TEventType>) -> TOutputType;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+Event+MapAsEventModifiers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "Event/MapAsEventModifiers", feature = "UnityEngine+InputForUI+Event+MapAsEventModifiers")]
    struct Event_MapAsEventModifiers, default = zeroed {
        implements {
            crate::UnityEngine::InputForUI::Event_IMapFn_1<crate::UnityEngine::InputForUI::EventModifiers>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Map<TEventType>(ev: __il::ByRefMut<TEventType>) -> crate::UnityEngine::InputForUI::EventModifiers;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+Event+MapAsEventSource")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "Event/MapAsEventSource", feature = "UnityEngine+InputForUI+Event+MapAsEventSource")]
    struct Event_MapAsEventSource, default = zeroed {
        implements {
            crate::UnityEngine::InputForUI::Event_IMapFn_1<crate::UnityEngine::InputForUI::EventSource>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Map<TEventType>(ev: __il::ByRefMut<TEventType>) -> crate::UnityEngine::InputForUI::EventSource;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+Event+MapAsObject")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "Event/MapAsObject", feature = "UnityEngine+InputForUI+Event+MapAsObject")]
    struct Event_MapAsObject, default = zeroed {
        implements {
            crate::UnityEngine::InputForUI::Event_IMapFn_1<__il::Gc<crate::UnityEngine::InputForUI::IEventProperties>>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Map<TEventType>(ev: __il::ByRefMut<TEventType>) -> __il::Gc<crate::UnityEngine::InputForUI::IEventProperties>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+Event+Type")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "Event/Type")]
    enum Event_Type: i32 {
        Invalid = 0i32,
        KeyEvent = 1i32,
        PointerEvent = 2i32,
        TextInputEvent = 3i32,
        IMECompositionEvent = 4i32,
        CommandEvent = 5i32,
        NavigationEvent = 6i32,
    }
}
