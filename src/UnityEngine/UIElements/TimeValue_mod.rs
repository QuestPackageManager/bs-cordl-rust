use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TimeValue")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TimeValue", feature = "UnityEngine+UIElements+TimeValue")]
    struct TimeValue {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::TimeValue>,
        }
        fields {
            pub m_Value: f32,
            pub m_Unit: crate::UnityEngine::UIElements::TimeUnit,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TimeValue+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::TimeValue_PropertyBag;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TimeValue0(other: crate::UnityEngine::UIElements::TimeValue) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_TimeUnit1(value: f32, unit: crate::UnityEngine::UIElements::TimeUnit) = ".ctor";
            inst fn _ctor_f32_0(value: f32) = ".ctor";
            inst fn get_unit() -> crate::UnityEngine::UIElements::TimeUnit;
            inst fn get_value() -> f32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::TimeValue, rhs: crate::UnityEngine::UIElements::TimeValue) -> bool;
            static fn op_Implicit(value: f32) -> crate::UnityEngine::UIElements::TimeValue;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::TimeValue, rhs: crate::UnityEngine::UIElements::TimeValue) -> bool;
            inst fn set_unit(value: crate::UnityEngine::UIElements::TimeUnit);
            inst fn set_value(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TimeValue+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TimeValue/PropertyBag", feature = "UnityEngine+UIElements+TimeValue+PropertyBag")]
    class TimeValue_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::TimeValue> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+TimeValue+PropertyBag+UnitProperty")]
            pub UnitProperty = crate::UnityEngine::UIElements::TimeValue_PropertyBag_UnitProperty;
            #[cfg(feature = "UnityEngine+UIElements+TimeValue+PropertyBag+ValueProperty")]
            pub ValueProperty = crate::UnityEngine::UIElements::TimeValue_PropertyBag_ValueProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TimeValue+PropertyBag+UnitProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TimeValue/PropertyBag/UnitProperty", feature = "UnityEngine+UIElements+TimeValue+PropertyBag+UnitProperty")]
    class TimeValue_PropertyBag_UnitProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TimeValue, crate::UnityEngine::UIElements::TimeUnit> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TimeValue>) -> crate::UnityEngine::UIElements::TimeUnit;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TimeValue>, value: crate::UnityEngine::UIElements::TimeUnit);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TimeValue+PropertyBag+ValueProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TimeValue/PropertyBag/ValueProperty", feature = "UnityEngine+UIElements+TimeValue+PropertyBag+ValueProperty")]
    class TimeValue_PropertyBag_ValueProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TimeValue, f32> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TimeValue>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TimeValue>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
