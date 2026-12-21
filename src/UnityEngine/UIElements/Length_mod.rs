use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Length")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Length", feature = "UnityEngine+UIElements+Length")]
    struct Length {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::Length>,
        }
        fields {
            pub m_Value: f32,
            pub m_Unit: crate::UnityEngine::UIElements::Length_Unit,
        }
        consts {
            k_MaxValue: f32 = 8388608f32;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Length+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::Length_PropertyBag;
            #[cfg(feature = "UnityEngine+UIElements+Length+Unit")]
            pub Unit = crate::UnityEngine::UIElements::Length_Unit;
        }
        methods {
            static fn Auto() -> crate::UnityEngine::UIElements::Length;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Length0(other: crate::UnityEngine::UIElements::Length) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsAuto() -> bool;
            inst fn IsNone() -> bool;
            static fn None() -> crate::UnityEngine::UIElements::Length;
            static fn Percent(value: f32) -> crate::UnityEngine::UIElements::Length;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_LengthUnit1(value: f32, unit: crate::UnityEngine::UIElements::LengthUnit) = ".ctor";
            inst fn _ctor_Length_Unit2(value: f32, unit: crate::UnityEngine::UIElements::Length_Unit) = ".ctor";
            inst fn _ctor_f32_0(value: f32) = ".ctor";
            inst fn get_unit() -> crate::UnityEngine::UIElements::LengthUnit;
            inst fn get_value() -> f32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::Length, rhs: crate::UnityEngine::UIElements::Length) -> bool;
            static fn op_Implicit(value: f32) -> crate::UnityEngine::UIElements::Length;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::Length, rhs: crate::UnityEngine::UIElements::Length) -> bool;
            inst fn set_unit(value: crate::UnityEngine::UIElements::LengthUnit);
            inst fn set_value(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Length+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Length/PropertyBag", feature = "UnityEngine+UIElements+Length+PropertyBag")]
    class Length_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::Length> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Length+PropertyBag+UnitProperty")]
            pub UnitProperty = crate::UnityEngine::UIElements::Length_PropertyBag_UnitProperty;
            #[cfg(feature = "UnityEngine+UIElements+Length+PropertyBag+ValueProperty")]
            pub ValueProperty = crate::UnityEngine::UIElements::Length_PropertyBag_ValueProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Length+PropertyBag+UnitProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Length/PropertyBag/UnitProperty", feature = "UnityEngine+UIElements+Length+PropertyBag+UnitProperty")]
    class Length_PropertyBag_UnitProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Length, crate::UnityEngine::UIElements::LengthUnit> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Length>) -> crate::UnityEngine::UIElements::LengthUnit;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Length>, value: crate::UnityEngine::UIElements::LengthUnit);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Length+PropertyBag+ValueProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Length/PropertyBag/ValueProperty", feature = "UnityEngine+UIElements+Length+PropertyBag+ValueProperty")]
    class Length_PropertyBag_ValueProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Length, f32> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Length>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Length>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Length+Unit")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Length/Unit")]
    enum Length_Unit: i32 {
        Auto = 2i32,
        None = 3i32,
        Percent = 1i32,
        Pixel = 0i32,
    }
}
