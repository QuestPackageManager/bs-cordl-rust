use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ShowTextOnGameEventController")]
cordl_type! {
    #[il2cpp("", "ShowTextOnGameEventController", feature = "ShowTextOnGameEventController")]
    class ShowTextOnGameEventController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _textFadeTransitions: __il::Gc<crate::GlobalNamespace::TextFadeTransitions>,
            pub _eventTextBindings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ShowTextOnGameEventController_EventTextBinding>>>,
        }
        types {
            #[cfg(feature = "ShowTextOnGameEventController+EventTextBinding")]
            pub EventTextBinding = crate::GlobalNamespace::ShowTextOnGameEventController_EventTextBinding;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ShowTextOnGameEventController+EventTextBinding")]
cordl_type! {
    #[il2cpp("", "ShowTextOnGameEventController/EventTextBinding", feature = "ShowTextOnGameEventController+EventTextBinding")]
    class ShowTextOnGameEventController_EventTextBinding: __il::Il2CppObject {
        fields {
            pub _signal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _delay: f32,
            pub _text: __il::Gc<__il::Il2CppString>,
            pub _textFadeTransitions: __il::Gc<crate::GlobalNamespace::TextFadeTransitions>,
        }
        methods {
            inst fn Deinit();
            inst fn HandleGameEvent();
            inst fn Init(textFadeTransitions: __il::Gc<crate::GlobalNamespace::TextFadeTransitions>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
