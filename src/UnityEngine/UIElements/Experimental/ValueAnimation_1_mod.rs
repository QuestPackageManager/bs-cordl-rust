use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Experimental+ValueAnimation_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "ValueAnimation`1", feature = "UnityEngine+UIElements+Experimental+ValueAnimation_1")]
    class ValueAnimation_1<T>: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::Experimental::IValueAnimationUpdate,
        }
        fields {
            pub m_StartTimeMs: i64,
            pub m_DurationMs: i32,
            pub _easingCurve_k__BackingField: __il::Gc<crate::System::Func_2<f32, f32>>,
            pub _isRunning_k__BackingField: bool,
            pub _onAnimationCompleted_k__BackingField: __il::Gc<crate::System::Action>,
            pub _autoRecycle_k__BackingField: bool,
            pub _recycled_k__BackingField: bool,
            pub _owner_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _valueUpdated_k__BackingField: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, T>>,
            pub _initialValue_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, T>>,
            pub _interpolator_k__BackingField: __il::Gc<crate::System::Func_4<T, T, f32, T>>,
            pub _from: T,
            pub fromValueSet: bool,
            pub _to_k__BackingField: T,
        }
        methods {
            inst fn CheckNotRecycled();
            static fn Create(e: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, interpolator: __il::Gc<crate::System::Func_4<T, T, f32, T>>) -> __il::Gc<crate::UnityEngine::UIElements::Experimental::ValueAnimation_1<T>>;
            inst fn KeepAlive() -> __il::Gc<crate::UnityEngine::UIElements::Experimental::ValueAnimation_1<T>>;
            ctor fn New();
            inst fn Recycle();
            inst fn Register();
            inst fn SetDefaultValues();
            inst fn SetOwner(e: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn Start();
            inst fn Stop();
            inst fn UnityEngine_UIElements_Experimental_IValueAnimationUpdate_Tick(currentTimeMs: i64) = "UnityEngine.UIElements.Experimental.IValueAnimationUpdate.Tick";
            inst fn Unregister();
            inst fn _ctor() = ".ctor";
            inst fn get_autoRecycle() -> bool;
            inst fn get_durationMs() -> i32;
            inst fn get_easingCurve() -> __il::Gc<crate::System::Func_2<f32, f32>>;
            inst fn get_from() -> T;
            inst fn get_initialValue() -> __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, T>>;
            inst fn get_interpolator() -> __il::Gc<crate::System::Func_4<T, T, f32, T>>;
            inst fn get_isRunning() -> bool;
            inst fn get_onAnimationCompleted() -> __il::Gc<crate::System::Action>;
            inst fn get_owner() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_recycled() -> bool;
            inst fn get_to() -> T;
            inst fn get_valueUpdated() -> __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, T>>;
            inst fn set_autoRecycle(value: bool);
            inst fn set_durationMs(value: i32);
            inst fn set_easingCurve(value: __il::Gc<crate::System::Func_2<f32, f32>>);
            inst fn set_from(value: T);
            inst fn set_initialValue(value: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, T>>);
            inst fn set_interpolator(value: __il::Gc<crate::System::Func_4<T, T, f32, T>>);
            inst fn set_isRunning(value: bool);
            inst fn set_onAnimationCompleted(value: __il::Gc<crate::System::Action>);
            inst fn set_owner(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_recycled(value: bool);
            inst fn set_to(value: T);
            inst fn set_valueUpdated(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, T>>);
        }
    }
}
