use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundRepeat")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundRepeat", feature = "UnityEngine+UIElements+BackgroundRepeat")]
    struct BackgroundRepeat {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::BackgroundRepeat>,
        }
        fields {
            pub x: crate::UnityEngine::UIElements::Repeat,
            pub y: crate::UnityEngine::UIElements::Repeat,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BackgroundRepeat+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::BackgroundRepeat_PropertyBag;
        }
        methods {
            inst fn Equals_BackgroundRepeat1(other: crate::UnityEngine::UIElements::BackgroundRepeat) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Initial() -> crate::UnityEngine::UIElements::BackgroundRepeat;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(repeatX: crate::UnityEngine::UIElements::Repeat, repeatY: crate::UnityEngine::UIElements::Repeat) = ".ctor";
            static fn op_Equality(style1: crate::UnityEngine::UIElements::BackgroundRepeat, style2: crate::UnityEngine::UIElements::BackgroundRepeat) -> bool;
            static fn op_Inequality(style1: crate::UnityEngine::UIElements::BackgroundRepeat, style2: crate::UnityEngine::UIElements::BackgroundRepeat) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundRepeat+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundRepeat/PropertyBag", feature = "UnityEngine+UIElements+BackgroundRepeat+PropertyBag")]
    class BackgroundRepeat_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::BackgroundRepeat> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+BackgroundRepeat+PropertyBag+XProperty")]
            pub XProperty = crate::UnityEngine::UIElements::BackgroundRepeat_PropertyBag_XProperty;
            #[cfg(feature = "UnityEngine+UIElements+BackgroundRepeat+PropertyBag+YProperty")]
            pub YProperty = crate::UnityEngine::UIElements::BackgroundRepeat_PropertyBag_YProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundRepeat+PropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundRepeat/PropertyBag/XProperty", feature = "UnityEngine+UIElements+BackgroundRepeat+PropertyBag+XProperty")]
    class BackgroundRepeat_PropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::BackgroundRepeat, crate::UnityEngine::UIElements::Repeat> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundRepeat>) -> crate::UnityEngine::UIElements::Repeat;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundRepeat>, value: crate::UnityEngine::UIElements::Repeat);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundRepeat+PropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundRepeat/PropertyBag/YProperty", feature = "UnityEngine+UIElements+BackgroundRepeat+PropertyBag+YProperty")]
    class BackgroundRepeat_PropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::BackgroundRepeat, crate::UnityEngine::UIElements::Repeat> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundRepeat>) -> crate::UnityEngine::UIElements::Repeat;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundRepeat>, value: crate::UnityEngine::UIElements::Repeat);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
