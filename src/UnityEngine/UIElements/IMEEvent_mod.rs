use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMEEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMEEvent", feature = "UnityEngine+UIElements+IMEEvent")]
    class IMEEvent: crate::UnityEngine::UIElements::EventBase_1<__il::Gc<crate::UnityEngine::UIElements::IMEEvent>> {
        fields {
            pub _compositionString_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn GetPooled(compositionString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::IMEEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_compositionString(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
