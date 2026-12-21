use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputBindingCompositeContext")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputBindingCompositeContext", feature = "UnityEngine+InputSystem+InputBindingCompositeContext")]
    struct InputBindingCompositeContext {
        fields {
            pub m_State: __il::Gc<crate::UnityEngine::InputSystem::InputActionState>,
            pub m_BindingIndex: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputBindingCompositeContext+DefaultComparer_1")]
            pub DefaultComparer_1<TValue> = crate::UnityEngine::InputSystem::InputBindingCompositeContext_DefaultComparer_1<TValue>;
            #[cfg(feature = "UnityEngine+InputSystem+InputBindingCompositeContext+PartBinding")]
            pub PartBinding = crate::UnityEngine::InputSystem::InputBindingCompositeContext_PartBinding;
        }
        methods {
            inst fn EvaluateMagnitude(partNumber: i32) -> f32;
            inst fn GetPressTime(partNumber: i32) -> f64;
            inst fn ReadValueAsButton(partNumber: i32) -> bool;
            inst fn ReadValueAsObject(partNumber: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadValue_ByRefMut1<TValue>(partNumber: i32, sourceControl: __il::ByRefMut<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>) -> TValue = "ReadValue";
            inst fn ReadValue_ByRefMut_TComparer3<TValue, TComparer>(partNumber: i32, sourceControl: __il::ByRefMut<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>, comparer: TComparer) -> TValue = "ReadValue";
            inst fn ReadValue_Il2CppObject_i32_4(partNumber: i32, buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32) = "ReadValue";
            inst fn ReadValue_TComparer2<TValue, TComparer>(partNumber: i32, comparer: TComparer) -> TValue = "ReadValue";
            inst fn ReadValue_i32_0<TValue>(partNumber: i32) -> TValue = "ReadValue";
            inst fn get_controls() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputBindingCompositeContext_PartBinding>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputBindingCompositeContext+DefaultComparer_1"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputBindingCompositeContext/DefaultComparer`1", feature = "UnityEngine+InputSystem+InputBindingCompositeContext+DefaultComparer_1")]
    struct InputBindingCompositeContext_DefaultComparer_1<TValue>, default = zeroed {
        implements {
            crate::System::Collections::Generic::IComparer_1<TValue>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Compare(x: TValue, y: TValue) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputBindingCompositeContext+PartBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputBindingCompositeContext/PartBinding", feature = "UnityEngine+InputSystem+InputBindingCompositeContext+PartBinding")]
    struct InputBindingCompositeContext_PartBinding {
        fields {
            pub _part_k__BackingField: i32,
            pub _control_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputControl>,
        }
        methods {
            inst fn get_control() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn get_part() -> i32;
            inst fn set_control(value: __il::Gc<crate::UnityEngine::InputSystem::InputControl>);
            inst fn set_part(value: i32);
        }
    }
}
