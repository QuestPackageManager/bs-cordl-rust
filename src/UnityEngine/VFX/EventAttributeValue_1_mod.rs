use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttributeValue_1")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttributeValue`1", feature = "UnityEngine+VFX+EventAttributeValue_1")]
    class EventAttributeValue_1<T>: crate::UnityEngine::VFX::EventAttribute, contract = EventAttributeValue_1_Methods {
        fields {
            pub m_HasFunc: __il::Gc<crate::System::Func_3<__il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>, i32, bool>>,
            pub m_ApplyFunc: __il::Gc<crate::System::Action_3<__il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>, i32, T>>,
            pub value: T,
        }
        methods {
            inst fn ApplyToVFX(eventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>) -> bool;
            ctor fn New(hasFunc: __il::Gc<crate::System::Func_3<__il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>, i32, bool>>, applyFunc: __il::Gc<crate::System::Action_3<__il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>, i32, T>>);
            inst fn _ctor(hasFunc: __il::Gc<crate::System::Func_3<__il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>, i32, bool>>, applyFunc: __il::Gc<crate::System::Action_3<__il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>, i32, T>>) = ".ctor";
        }
    }
}
