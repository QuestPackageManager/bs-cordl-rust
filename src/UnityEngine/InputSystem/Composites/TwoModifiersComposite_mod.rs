use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Composites+TwoModifiersComposite")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "TwoModifiersComposite", feature = "UnityEngine+InputSystem+Composites+TwoModifiersComposite")]
    class TwoModifiersComposite: crate::UnityEngine::InputSystem::InputBindingComposite {
        fields {
            pub modifier1: i32,
            pub modifier2: i32,
            pub binding: i32,
            pub overrideModifiersNeedToBePressedFirst: bool,
            pub modifiersOrder: crate::UnityEngine::InputSystem::Composites::TwoModifiersComposite_ModifiersOrder,
            pub m_ValueSizeInBytes: i32,
            pub m_ValueType: __il::Gc<crate::System::Type>,
            pub m_BindingIsButton: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Composites+TwoModifiersComposite+ModifiersOrder")]
            pub ModifiersOrder = crate::UnityEngine::InputSystem::Composites::TwoModifiersComposite_ModifiersOrder;
        }
        methods {
            virtual(8) fn EvaluateMagnitude(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            virtual(9) fn FinishSetup(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>);
            inst fn ModifiersArePressed(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> bool;
            ctor fn New();
            virtual(6) fn ReadValue(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>, buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32);
            virtual(7) fn ReadValueAsObject(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_valueSizeInBytes() -> i32;
            virtual(4) fn get_valueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Composites+TwoModifiersComposite+ModifiersOrder"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "TwoModifiersComposite/ModifiersOrder")]
    enum TwoModifiersComposite_ModifiersOrder: i32 {
        Default = 0i32,
        Ordered = 1i32,
        Unordered = 2i32,
    }
}
