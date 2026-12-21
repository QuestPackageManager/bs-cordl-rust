use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EasingFunction")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EasingFunction", feature = "UnityEngine+UIElements+EasingFunction")]
    struct EasingFunction {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::EasingFunction>,
        }
        fields {
            pub m_Mode: crate::UnityEngine::UIElements::EasingMode,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+EasingFunction+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::EasingFunction_PropertyBag;
        }
        methods {
            inst fn Equals_EasingFunction0(other: crate::UnityEngine::UIElements::EasingFunction) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(mode: crate::UnityEngine::UIElements::EasingMode) = ".ctor";
            inst fn get_mode() -> crate::UnityEngine::UIElements::EasingMode;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::EasingFunction, rhs: crate::UnityEngine::UIElements::EasingFunction) -> bool;
            static fn op_Implicit(easingMode: crate::UnityEngine::UIElements::EasingMode) -> crate::UnityEngine::UIElements::EasingFunction;
            inst fn set_mode(value: crate::UnityEngine::UIElements::EasingMode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EasingFunction+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EasingFunction/PropertyBag", feature = "UnityEngine+UIElements+EasingFunction+PropertyBag")]
    class EasingFunction_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::EasingFunction> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+EasingFunction+PropertyBag+ModeProperty")]
            pub ModeProperty = crate::UnityEngine::UIElements::EasingFunction_PropertyBag_ModeProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EasingFunction+PropertyBag+ModeProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EasingFunction/PropertyBag/ModeProperty", feature = "UnityEngine+UIElements+EasingFunction+PropertyBag+ModeProperty")]
    class EasingFunction_PropertyBag_ModeProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::EasingFunction, crate::UnityEngine::UIElements::EasingMode> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::EasingFunction>) -> crate::UnityEngine::UIElements::EasingMode;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::EasingFunction>, value: crate::UnityEngine::UIElements::EasingMode);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
