use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ChangeEvent_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ChangeEvent`1", feature = "UnityEngine+UIElements+ChangeEvent_1")]
    class ChangeEvent_1<T>: crate::UnityEngine::UIElements::EventBase_1<__il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<T>>>, fields_at = 0x64 {
        fields {
            pub _previousValue_k__BackingField: T,
            pub _newValue_k__BackingField: T,
        }
        methods {
            static fn GetPooled(previousValue: T, newValue: T) -> __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<T>>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_newValue() -> T;
            inst fn get_previousValue() -> T;
            inst fn set_newValue(value: T);
            inst fn set_previousValue(value: T);
        }
    }
}
