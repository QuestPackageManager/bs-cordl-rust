use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Rotate")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Rotate", feature = "UnityEngine+UIElements+Rotate")]
    struct Rotate {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::Rotate>,
        }
        fields {
            pub m_Angle: crate::UnityEngine::UIElements::Angle,
            pub m_Axis: crate::UnityEngine::Vector3,
            pub m_IsNone: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Rotate+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::Rotate_PropertyBag;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Rotate0(other: crate::UnityEngine::UIElements::Rotate) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Initial() -> crate::UnityEngine::UIElements::Rotate;
            static fn None() -> crate::UnityEngine::UIElements::Rotate;
            inst fn ToQuaternion() -> crate::UnityEngine::Quaternion;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Angle1(angle: crate::UnityEngine::UIElements::Angle) = ".ctor";
            inst fn _ctor_Angle_Vector3_0(angle: crate::UnityEngine::UIElements::Angle, axis: crate::UnityEngine::Vector3) = ".ctor";
            inst fn _ctor_Quaternion2(quaternion: crate::UnityEngine::Quaternion) = ".ctor";
            inst fn get_angle() -> crate::UnityEngine::UIElements::Angle;
            inst fn get_axis() -> crate::UnityEngine::Vector3;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::Rotate, rhs: crate::UnityEngine::UIElements::Rotate) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::Rotate, rhs: crate::UnityEngine::UIElements::Rotate) -> bool;
            inst fn set_angle(value: crate::UnityEngine::UIElements::Angle);
            inst fn set_axis(value: crate::UnityEngine::Vector3);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Rotate+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Rotate/PropertyBag", feature = "UnityEngine+UIElements+Rotate+PropertyBag")]
    class Rotate_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::Rotate> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Rotate+PropertyBag+AngleProperty")]
            pub AngleProperty = crate::UnityEngine::UIElements::Rotate_PropertyBag_AngleProperty;
            #[cfg(feature = "UnityEngine+UIElements+Rotate+PropertyBag+AxisProperty")]
            pub AxisProperty = crate::UnityEngine::UIElements::Rotate_PropertyBag_AxisProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Rotate+PropertyBag+AngleProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Rotate/PropertyBag/AngleProperty", feature = "UnityEngine+UIElements+Rotate+PropertyBag+AngleProperty")]
    class Rotate_PropertyBag_AngleProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Rotate, crate::UnityEngine::UIElements::Angle> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Rotate>) -> crate::UnityEngine::UIElements::Angle;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Rotate>, value: crate::UnityEngine::UIElements::Angle);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Rotate+PropertyBag+AxisProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Rotate/PropertyBag/AxisProperty", feature = "UnityEngine+UIElements+Rotate+PropertyBag+AxisProperty")]
    class Rotate_PropertyBag_AxisProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Rotate, crate::UnityEngine::Vector3> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Rotate>) -> crate::UnityEngine::Vector3;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Rotate>, value: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
