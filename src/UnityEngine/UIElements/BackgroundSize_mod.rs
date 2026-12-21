use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundSize")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundSize", feature = "UnityEngine+UIElements+BackgroundSize")]
    struct BackgroundSize {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::BackgroundSize>,
        }
        fields {
            pub m_SizeType: crate::UnityEngine::UIElements::BackgroundSizeType,
            pub m_X: crate::UnityEngine::UIElements::Length,
            pub m_Y: crate::UnityEngine::UIElements::Length,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BackgroundSize+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::BackgroundSize_PropertyBag;
        }
        methods {
            inst fn Equals_BackgroundSize1(other: crate::UnityEngine::UIElements::BackgroundSize) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Initial() -> crate::UnityEngine::UIElements::BackgroundSize;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_BackgroundSizeType1(sizeType: crate::UnityEngine::UIElements::BackgroundSizeType) = ".ctor";
            inst fn _ctor_Length_Length0(sizeX: crate::UnityEngine::UIElements::Length, sizeY: crate::UnityEngine::UIElements::Length) = ".ctor";
            inst fn get_sizeType() -> crate::UnityEngine::UIElements::BackgroundSizeType;
            inst fn get_x() -> crate::UnityEngine::UIElements::Length;
            inst fn get_y() -> crate::UnityEngine::UIElements::Length;
            static fn op_Equality(style1: crate::UnityEngine::UIElements::BackgroundSize, style2: crate::UnityEngine::UIElements::BackgroundSize) -> bool;
            static fn op_Inequality(style1: crate::UnityEngine::UIElements::BackgroundSize, style2: crate::UnityEngine::UIElements::BackgroundSize) -> bool;
            inst fn set_sizeType(value: crate::UnityEngine::UIElements::BackgroundSizeType);
            inst fn set_x(value: crate::UnityEngine::UIElements::Length);
            inst fn set_y(value: crate::UnityEngine::UIElements::Length);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundSize+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundSize/PropertyBag", feature = "UnityEngine+UIElements+BackgroundSize+PropertyBag")]
    class BackgroundSize_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::BackgroundSize> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+BackgroundSize+PropertyBag+SizeTypeProperty")]
            pub SizeTypeProperty = crate::UnityEngine::UIElements::BackgroundSize_PropertyBag_SizeTypeProperty;
            #[cfg(feature = "UnityEngine+UIElements+BackgroundSize+PropertyBag+XProperty")]
            pub XProperty = crate::UnityEngine::UIElements::BackgroundSize_PropertyBag_XProperty;
            #[cfg(feature = "UnityEngine+UIElements+BackgroundSize+PropertyBag+YProperty")]
            pub YProperty = crate::UnityEngine::UIElements::BackgroundSize_PropertyBag_YProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundSize+PropertyBag+SizeTypeProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundSize/PropertyBag/SizeTypeProperty", feature = "UnityEngine+UIElements+BackgroundSize+PropertyBag+SizeTypeProperty")]
    class BackgroundSize_PropertyBag_SizeTypeProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::BackgroundSize, crate::UnityEngine::UIElements::BackgroundSizeType> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>) -> crate::UnityEngine::UIElements::BackgroundSizeType;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>, value: crate::UnityEngine::UIElements::BackgroundSizeType);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundSize+PropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundSize/PropertyBag/XProperty", feature = "UnityEngine+UIElements+BackgroundSize+PropertyBag+XProperty")]
    class BackgroundSize_PropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::BackgroundSize, crate::UnityEngine::UIElements::Length> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>) -> crate::UnityEngine::UIElements::Length;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>, value: crate::UnityEngine::UIElements::Length);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundSize+PropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundSize/PropertyBag/YProperty", feature = "UnityEngine+UIElements+BackgroundSize+PropertyBag+YProperty")]
    class BackgroundSize_PropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::BackgroundSize, crate::UnityEngine::UIElements::Length> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>) -> crate::UnityEngine::UIElements::Length;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>, value: crate::UnityEngine::UIElements::Length);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
