use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Angle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Angle", feature = "UnityEngine+UIElements+Angle")]
    struct Angle {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::Angle>,
        }
        fields {
            pub m_Value: f32,
            pub m_Unit: crate::UnityEngine::UIElements::Angle_Unit,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Angle+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::Angle_PropertyBag;
            #[cfg(feature = "UnityEngine+UIElements+Angle+Unit")]
            pub Unit = crate::UnityEngine::UIElements::Angle_Unit;
        }
        methods {
            inst fn Equals_Angle0(other: crate::UnityEngine::UIElements::Angle) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsNone() -> bool;
            static fn None() -> crate::UnityEngine::UIElements::Angle;
            inst fn ToDegrees() -> f32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_AngleUnit0(value: f32, unit: crate::UnityEngine::UIElements::AngleUnit) = ".ctor";
            inst fn _ctor_Angle_Unit1(value: f32, unit: crate::UnityEngine::UIElements::Angle_Unit) = ".ctor";
            inst fn get_unit() -> crate::UnityEngine::UIElements::AngleUnit;
            inst fn get_value() -> f32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::Angle, rhs: crate::UnityEngine::UIElements::Angle) -> bool;
            static fn op_Implicit(value: f32) -> crate::UnityEngine::UIElements::Angle;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::Angle, rhs: crate::UnityEngine::UIElements::Angle) -> bool;
            inst fn set_unit(value: crate::UnityEngine::UIElements::AngleUnit);
            inst fn set_value(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Angle+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Angle/PropertyBag", feature = "UnityEngine+UIElements+Angle+PropertyBag")]
    class Angle_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::Angle> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Angle+PropertyBag+UnitProperty")]
            pub UnitProperty = crate::UnityEngine::UIElements::Angle_PropertyBag_UnitProperty;
            #[cfg(feature = "UnityEngine+UIElements+Angle+PropertyBag+ValueProperty")]
            pub ValueProperty = crate::UnityEngine::UIElements::Angle_PropertyBag_ValueProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Angle+PropertyBag+UnitProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Angle/PropertyBag/UnitProperty", feature = "UnityEngine+UIElements+Angle+PropertyBag+UnitProperty")]
    class Angle_PropertyBag_UnitProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Angle, crate::UnityEngine::UIElements::AngleUnit> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Angle>) -> crate::UnityEngine::UIElements::AngleUnit;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Angle>, value: crate::UnityEngine::UIElements::AngleUnit);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Angle+PropertyBag+ValueProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Angle/PropertyBag/ValueProperty", feature = "UnityEngine+UIElements+Angle+PropertyBag+ValueProperty")]
    class Angle_PropertyBag_ValueProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Angle, f32> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Angle>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Angle>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Angle+Unit")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Angle/Unit")]
    enum Angle_Unit: i32 {
        Degree = 0i32,
        Gradian = 1i32,
        None = 4i32,
        Radian = 2i32,
        Turn = 3i32,
    }
}
