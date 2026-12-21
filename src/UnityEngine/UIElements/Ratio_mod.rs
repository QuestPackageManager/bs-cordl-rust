use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Ratio")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Ratio", feature = "UnityEngine+UIElements+Ratio")]
    struct Ratio {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::Ratio>,
        }
        fields {
            pub m_Value: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Ratio+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::Ratio_PropertyBag;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Ratio0(other: crate::UnityEngine::UIElements::Ratio) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsAuto() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(value: f32) = ".ctor";
            inst fn get_value() -> f32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::Ratio, rhs: crate::UnityEngine::UIElements::Ratio) -> bool;
            static fn op_Implicit_Ratio1(value: crate::UnityEngine::UIElements::Ratio) -> f32 = "op_Implicit";
            static fn op_Implicit_f32_0(value: f32) -> crate::UnityEngine::UIElements::Ratio = "op_Implicit";
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::Ratio, rhs: crate::UnityEngine::UIElements::Ratio) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Ratio+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Ratio/PropertyBag", feature = "UnityEngine+UIElements+Ratio+PropertyBag")]
    class Ratio_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::Ratio> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Ratio+PropertyBag+AutoProperty")]
            pub AutoProperty = crate::UnityEngine::UIElements::Ratio_PropertyBag_AutoProperty;
            #[cfg(feature = "UnityEngine+UIElements+Ratio+PropertyBag+ValueProperty")]
            pub ValueProperty = crate::UnityEngine::UIElements::Ratio_PropertyBag_ValueProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Ratio+PropertyBag+AutoProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Ratio/PropertyBag/AutoProperty", feature = "UnityEngine+UIElements+Ratio+PropertyBag+AutoProperty")]
    class Ratio_PropertyBag_AutoProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Ratio, bool> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Ratio>) -> bool;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Ratio>, value: bool);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Ratio+PropertyBag+ValueProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Ratio/PropertyBag/ValueProperty", feature = "UnityEngine+UIElements+Ratio+PropertyBag+ValueProperty")]
    class Ratio_PropertyBag_ValueProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Ratio, f32> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Ratio>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Ratio>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
