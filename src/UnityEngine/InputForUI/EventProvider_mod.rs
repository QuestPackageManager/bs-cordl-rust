use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+EventProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "EventProvider", feature = "UnityEngine+InputForUI+EventProvider")]
    class EventProvider: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputForUI+EventProvider+Registration")]
            pub Registration = crate::UnityEngine::InputForUI::EventProvider_Registration;
        }
        methods {
            static fn Bootstrap();
            static fn Dispatch(ev: __il::ByRef<crate::UnityEngine::InputForUI::Event>);
            static fn Initialize();
            static fn NotifyUpdate();
            static fn OnFocusChanged(focus: bool);
            static fn SetEnabled(enable: bool);
            static fn SetInputSystemProvider(_cordl_impl: __il::Gc<crate::UnityEngine::InputForUI::IEventProviderImpl>);
            static fn Shutdown();
            static fn Subscribe(handler: __il::Gc<crate::UnityEngine::InputForUI::EventConsumer>, priority: i32, playerId: crate::System::Nullable_1<i32>, _cordl_type: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputForUI::Event_Type>>);
            static fn Unsubscribe(handler: __il::Gc<crate::UnityEngine::InputForUI::EventConsumer>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+EventProvider+Registration")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "EventProvider/Registration", feature = "UnityEngine+InputForUI+EventProvider+Registration")]
    struct EventProvider_Registration {
        fields {
            pub handler: __il::Gc<crate::UnityEngine::InputForUI::EventConsumer>,
            pub priority: i32,
            pub playerId: crate::System::Nullable_1<i32>,
            pub _types: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::UnityEngine::InputForUI::Event_Type>>,
        }
    }
}
