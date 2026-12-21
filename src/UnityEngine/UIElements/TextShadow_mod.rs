use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextShadow")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextShadow", feature = "UnityEngine+UIElements+TextShadow")]
    struct TextShadow {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::TextShadow>,
        }
        fields {
            pub offset: crate::UnityEngine::Vector2,
            pub blurRadius: f32,
            pub color: crate::UnityEngine::Color,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TextShadow+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::TextShadow_PropertyBag;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TextShadow1(other: crate::UnityEngine::UIElements::TextShadow) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn LerpUnclamped(a: crate::UnityEngine::UIElements::TextShadow, b: crate::UnityEngine::UIElements::TextShadow, t: f32) -> crate::UnityEngine::UIElements::TextShadow;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(style1: crate::UnityEngine::UIElements::TextShadow, style2: crate::UnityEngine::UIElements::TextShadow) -> bool;
            static fn op_Inequality(style1: crate::UnityEngine::UIElements::TextShadow, style2: crate::UnityEngine::UIElements::TextShadow) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextShadow+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextShadow/PropertyBag", feature = "UnityEngine+UIElements+TextShadow+PropertyBag")]
    class TextShadow_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::TextShadow> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+TextShadow+PropertyBag+BlurRadiusProperty")]
            pub BlurRadiusProperty = crate::UnityEngine::UIElements::TextShadow_PropertyBag_BlurRadiusProperty;
            #[cfg(feature = "UnityEngine+UIElements+TextShadow+PropertyBag+ColorProperty")]
            pub ColorProperty = crate::UnityEngine::UIElements::TextShadow_PropertyBag_ColorProperty;
            #[cfg(feature = "UnityEngine+UIElements+TextShadow+PropertyBag+OffsetProperty")]
            pub OffsetProperty = crate::UnityEngine::UIElements::TextShadow_PropertyBag_OffsetProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextShadow+PropertyBag+BlurRadiusProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextShadow/PropertyBag/BlurRadiusProperty", feature = "UnityEngine+UIElements+TextShadow+PropertyBag+BlurRadiusProperty")]
    class TextShadow_PropertyBag_BlurRadiusProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TextShadow, f32> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextShadow>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextShadow>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextShadow+PropertyBag+ColorProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextShadow/PropertyBag/ColorProperty", feature = "UnityEngine+UIElements+TextShadow+PropertyBag+ColorProperty")]
    class TextShadow_PropertyBag_ColorProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TextShadow, crate::UnityEngine::Color> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextShadow>) -> crate::UnityEngine::Color;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextShadow>, value: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextShadow+PropertyBag+OffsetProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextShadow/PropertyBag/OffsetProperty", feature = "UnityEngine+UIElements+TextShadow+PropertyBag+OffsetProperty")]
    class TextShadow_PropertyBag_OffsetProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TextShadow, crate::UnityEngine::Vector2> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextShadow>) -> crate::UnityEngine::Vector2;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextShadow>, value: crate::UnityEngine::Vector2);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
