use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_ObjectPool_1")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_ObjectPool`1", feature = "TMPro+TMP_ObjectPool_1")]
    class TMP_ObjectPool_1<T>: __il::Il2CppObject {
        fields {
            pub m_Stack: __il::Gc<crate::System::Collections::Generic::Stack_1<T>>,
            pub m_ActionOnGet: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>,
            pub m_ActionOnRelease: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>,
            pub _countAll_k__BackingField: i32,
        }
        methods {
            inst fn Get() -> T;
            ctor fn New(actionOnGet: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>, actionOnRelease: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>);
            inst fn Release(element: T);
            inst fn _ctor(actionOnGet: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>, actionOnRelease: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>) = ".ctor";
            inst fn get_countActive() -> i32;
            inst fn get_countAll() -> i32;
            inst fn get_countInactive() -> i32;
            inst fn set_countAll(value: i32);
        }
    }
}
