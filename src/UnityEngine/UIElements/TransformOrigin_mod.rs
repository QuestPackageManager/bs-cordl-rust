use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TransformOrigin")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TransformOrigin", feature = "UnityEngine+UIElements+TransformOrigin")]
    struct TransformOrigin {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::TransformOrigin>,
        }
        fields {
            pub m_X: crate::UnityEngine::UIElements::Length,
            pub m_Y: crate::UnityEngine::UIElements::Length,
            pub m_Z: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TransformOrigin+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::TransformOrigin_PropertyBag;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TransformOrigin0(other: crate::UnityEngine::UIElements::TransformOrigin) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Initial() -> crate::UnityEngine::UIElements::TransformOrigin;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Length_Length_f32_0(x: crate::UnityEngine::UIElements::Length, y: crate::UnityEngine::UIElements::Length, z: f32) = ".ctor";
            inst fn _ctor_Vector3_1(vector: crate::UnityEngine::Vector3) = ".ctor";
            inst fn get_x() -> crate::UnityEngine::UIElements::Length;
            inst fn get_y() -> crate::UnityEngine::UIElements::Length;
            inst fn get_z() -> f32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::TransformOrigin, rhs: crate::UnityEngine::UIElements::TransformOrigin) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::TransformOrigin, rhs: crate::UnityEngine::UIElements::TransformOrigin) -> bool;
            inst fn set_x(value: crate::UnityEngine::UIElements::Length);
            inst fn set_y(value: crate::UnityEngine::UIElements::Length);
            inst fn set_z(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TransformOrigin+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TransformOrigin/PropertyBag", feature = "UnityEngine+UIElements+TransformOrigin+PropertyBag")]
    class TransformOrigin_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::TransformOrigin> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+TransformOrigin+PropertyBag+XProperty")]
            pub XProperty = crate::UnityEngine::UIElements::TransformOrigin_PropertyBag_XProperty;
            #[cfg(feature = "UnityEngine+UIElements+TransformOrigin+PropertyBag+YProperty")]
            pub YProperty = crate::UnityEngine::UIElements::TransformOrigin_PropertyBag_YProperty;
            #[cfg(feature = "UnityEngine+UIElements+TransformOrigin+PropertyBag+ZProperty")]
            pub ZProperty = crate::UnityEngine::UIElements::TransformOrigin_PropertyBag_ZProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TransformOrigin+PropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TransformOrigin/PropertyBag/XProperty", feature = "UnityEngine+UIElements+TransformOrigin+PropertyBag+XProperty")]
    class TransformOrigin_PropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TransformOrigin, crate::UnityEngine::UIElements::Length> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>) -> crate::UnityEngine::UIElements::Length;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>, value: crate::UnityEngine::UIElements::Length);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TransformOrigin+PropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TransformOrigin/PropertyBag/YProperty", feature = "UnityEngine+UIElements+TransformOrigin+PropertyBag+YProperty")]
    class TransformOrigin_PropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TransformOrigin, crate::UnityEngine::UIElements::Length> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>) -> crate::UnityEngine::UIElements::Length;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>, value: crate::UnityEngine::UIElements::Length);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TransformOrigin+PropertyBag+ZProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TransformOrigin/PropertyBag/ZProperty", feature = "UnityEngine+UIElements+TransformOrigin+PropertyBag+ZProperty")]
    class TransformOrigin_PropertyBag_ZProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TransformOrigin, f32> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
