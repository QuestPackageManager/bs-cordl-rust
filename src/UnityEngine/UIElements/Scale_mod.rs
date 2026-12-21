use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Scale")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Scale", feature = "UnityEngine+UIElements+Scale")]
    struct Scale {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::Scale>,
        }
        fields {
            pub m_Scale: crate::UnityEngine::Vector3,
            pub m_IsNone: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Scale+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::Scale_PropertyBag;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Scale0(other: crate::UnityEngine::UIElements::Scale) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Initial() -> crate::UnityEngine::UIElements::Scale;
            static fn None() -> crate::UnityEngine::UIElements::Scale;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(scale: crate::UnityEngine::Vector3) = ".ctor";
            inst fn get_value() -> crate::UnityEngine::Vector3;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::Scale, rhs: crate::UnityEngine::UIElements::Scale) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::Scale, rhs: crate::UnityEngine::UIElements::Scale) -> bool;
            inst fn set_value(value: crate::UnityEngine::Vector3);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Scale+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Scale/PropertyBag", feature = "UnityEngine+UIElements+Scale+PropertyBag")]
    class Scale_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::Scale> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Scale+PropertyBag+ValueProperty")]
            pub ValueProperty = crate::UnityEngine::UIElements::Scale_PropertyBag_ValueProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Scale+PropertyBag+ValueProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Scale/PropertyBag/ValueProperty", feature = "UnityEngine+UIElements+Scale+PropertyBag+ValueProperty")]
    class Scale_PropertyBag_ValueProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Scale, crate::UnityEngine::Vector3> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Scale>) -> crate::UnityEngine::Vector3;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Scale>, value: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
