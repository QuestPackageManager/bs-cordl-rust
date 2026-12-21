use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Translate")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Translate", feature = "UnityEngine+UIElements+Translate")]
    struct Translate {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::Translate>,
        }
        fields {
            pub m_X: crate::UnityEngine::UIElements::Length,
            pub m_Y: crate::UnityEngine::UIElements::Length,
            pub m_Z: f32,
            pub m_isNone: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Translate+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::Translate_PropertyBag;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Translate0(other: crate::UnityEngine::UIElements::Translate) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn None() -> crate::UnityEngine::UIElements::Translate;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Length_Length_f32_0(x: crate::UnityEngine::UIElements::Length, y: crate::UnityEngine::UIElements::Length, z: f32) = ".ctor";
            inst fn _ctor_Vector3_1(v: crate::UnityEngine::Vector3) = ".ctor";
            inst fn get_x() -> crate::UnityEngine::UIElements::Length;
            inst fn get_y() -> crate::UnityEngine::UIElements::Length;
            inst fn get_z() -> f32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::Translate, rhs: crate::UnityEngine::UIElements::Translate) -> bool;
            static fn op_Implicit(v: crate::UnityEngine::Vector3) -> crate::UnityEngine::UIElements::Translate;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::Translate, rhs: crate::UnityEngine::UIElements::Translate) -> bool;
            inst fn set_x(value: crate::UnityEngine::UIElements::Length);
            inst fn set_y(value: crate::UnityEngine::UIElements::Length);
            inst fn set_z(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Translate+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Translate/PropertyBag", feature = "UnityEngine+UIElements+Translate+PropertyBag")]
    class Translate_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::Translate> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Translate+PropertyBag+XProperty")]
            pub XProperty = crate::UnityEngine::UIElements::Translate_PropertyBag_XProperty;
            #[cfg(feature = "UnityEngine+UIElements+Translate+PropertyBag+YProperty")]
            pub YProperty = crate::UnityEngine::UIElements::Translate_PropertyBag_YProperty;
            #[cfg(feature = "UnityEngine+UIElements+Translate+PropertyBag+ZProperty")]
            pub ZProperty = crate::UnityEngine::UIElements::Translate_PropertyBag_ZProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Translate+PropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Translate/PropertyBag/XProperty", feature = "UnityEngine+UIElements+Translate+PropertyBag+XProperty")]
    class Translate_PropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Translate, crate::UnityEngine::UIElements::Length> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Translate>) -> crate::UnityEngine::UIElements::Length;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Translate>, value: crate::UnityEngine::UIElements::Length);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Translate+PropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Translate/PropertyBag/YProperty", feature = "UnityEngine+UIElements+Translate+PropertyBag+YProperty")]
    class Translate_PropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Translate, crate::UnityEngine::UIElements::Length> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Translate>) -> crate::UnityEngine::UIElements::Length;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Translate>, value: crate::UnityEngine::UIElements::Length);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Translate+PropertyBag+ZProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Translate/PropertyBag/ZProperty", feature = "UnityEngine+UIElements+Translate+PropertyBag+ZProperty")]
    class Translate_PropertyBag_ZProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Translate, f32> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Translate>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Translate>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
