use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundPosition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundPosition", feature = "UnityEngine+UIElements+BackgroundPosition")]
    struct BackgroundPosition {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::BackgroundPosition>,
        }
        fields {
            pub keyword: crate::UnityEngine::UIElements::BackgroundPositionKeyword,
            pub offset: crate::UnityEngine::UIElements::Length,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BackgroundPosition+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::BackgroundPosition_PropertyBag;
        }
        methods {
            inst fn Equals_BackgroundPosition1(other: crate::UnityEngine::UIElements::BackgroundPosition) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Initial() -> crate::UnityEngine::UIElements::BackgroundPosition;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_BackgroundPositionKeyword0(keyword: crate::UnityEngine::UIElements::BackgroundPositionKeyword) = ".ctor";
            inst fn _ctor_Length1(keyword: crate::UnityEngine::UIElements::BackgroundPositionKeyword, offset: crate::UnityEngine::UIElements::Length) = ".ctor";
            static fn op_Equality(style1: crate::UnityEngine::UIElements::BackgroundPosition, style2: crate::UnityEngine::UIElements::BackgroundPosition) -> bool;
            static fn op_Inequality(style1: crate::UnityEngine::UIElements::BackgroundPosition, style2: crate::UnityEngine::UIElements::BackgroundPosition) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundPosition+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundPosition/PropertyBag", feature = "UnityEngine+UIElements+BackgroundPosition+PropertyBag")]
    class BackgroundPosition_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::BackgroundPosition> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+BackgroundPosition+PropertyBag+KeywordProperty")]
            pub KeywordProperty = crate::UnityEngine::UIElements::BackgroundPosition_PropertyBag_KeywordProperty;
            #[cfg(feature = "UnityEngine+UIElements+BackgroundPosition+PropertyBag+OffsetProperty")]
            pub OffsetProperty = crate::UnityEngine::UIElements::BackgroundPosition_PropertyBag_OffsetProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+BackgroundPosition+PropertyBag+KeywordProperty"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundPosition/PropertyBag/KeywordProperty", feature = "UnityEngine+UIElements+BackgroundPosition+PropertyBag+KeywordProperty")]
    class BackgroundPosition_PropertyBag_KeywordProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::BackgroundPosition, crate::UnityEngine::UIElements::BackgroundPositionKeyword> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundPosition>) -> crate::UnityEngine::UIElements::BackgroundPositionKeyword;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundPosition>, value: crate::UnityEngine::UIElements::BackgroundPositionKeyword);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundPosition+PropertyBag+OffsetProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundPosition/PropertyBag/OffsetProperty", feature = "UnityEngine+UIElements+BackgroundPosition+PropertyBag+OffsetProperty")]
    class BackgroundPosition_PropertyBag_OffsetProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::BackgroundPosition, crate::UnityEngine::UIElements::Length> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundPosition>) -> crate::UnityEngine::UIElements::Length;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundPosition>, value: crate::UnityEngine::UIElements::Length);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
