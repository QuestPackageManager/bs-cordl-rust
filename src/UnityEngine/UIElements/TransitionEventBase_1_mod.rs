use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TransitionEventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TransitionEventBase`1", feature = "UnityEngine+UIElements+TransitionEventBase_1")]
    class TransitionEventBase_1<T>: crate::UnityEngine::UIElements::EventBase_1<T>, contract = TransitionEventBase_1_Methods {
        fields {
            pub _stylePropertyNames_k__BackingField: crate::UnityEngine::UIElements::StylePropertyNameCollection,
            pub _elapsedTime_k__BackingField: f64,
        }
        methods {
            static fn GetPooled(stylePropertyName: crate::UnityEngine::UIElements::StylePropertyName, elapsedTime: f64) -> T;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_stylePropertyNames() -> crate::UnityEngine::UIElements::StylePropertyNameCollection;
            inst fn set_elapsedTime(value: f64);
        }
    }
}
