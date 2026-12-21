use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextAutoSize")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextAutoSize", feature = "UnityEngine+UIElements+TextAutoSize")]
    struct TextAutoSize {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::TextAutoSize>,
        }
        fields {
            pub _mode_k__BackingField: crate::UnityEngine::UIElements::TextAutoSizeMode,
            pub _minSize_k__BackingField: crate::UnityEngine::UIElements::Length,
            pub _maxSize_k__BackingField: crate::UnityEngine::UIElements::Length,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TextAutoSize+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::TextAutoSize_PropertyBag;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TextAutoSize0(other: crate::UnityEngine::UIElements::TextAutoSize) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn None() -> crate::UnityEngine::UIElements::TextAutoSize;
            inst fn get_maxSize() -> crate::UnityEngine::UIElements::Length;
            inst fn get_minSize() -> crate::UnityEngine::UIElements::Length;
            inst fn get_mode() -> crate::UnityEngine::UIElements::TextAutoSizeMode;
            static fn op_Equality(left: crate::UnityEngine::UIElements::TextAutoSize, right: crate::UnityEngine::UIElements::TextAutoSize) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::UIElements::TextAutoSize, right: crate::UnityEngine::UIElements::TextAutoSize) -> bool;
            inst fn set_maxSize(value: crate::UnityEngine::UIElements::Length);
            inst fn set_minSize(value: crate::UnityEngine::UIElements::Length);
            inst fn set_mode(value: crate::UnityEngine::UIElements::TextAutoSizeMode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextAutoSize+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextAutoSize/PropertyBag", feature = "UnityEngine+UIElements+TextAutoSize+PropertyBag")]
    class TextAutoSize_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::TextAutoSize> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+TextAutoSize+PropertyBag+MaxSizeProperty")]
            pub MaxSizeProperty = crate::UnityEngine::UIElements::TextAutoSize_PropertyBag_MaxSizeProperty;
            #[cfg(feature = "UnityEngine+UIElements+TextAutoSize+PropertyBag+MinSizeProperty")]
            pub MinSizeProperty = crate::UnityEngine::UIElements::TextAutoSize_PropertyBag_MinSizeProperty;
            #[cfg(feature = "UnityEngine+UIElements+TextAutoSize+PropertyBag+ModeProperty")]
            pub ModeProperty = crate::UnityEngine::UIElements::TextAutoSize_PropertyBag_ModeProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextAutoSize+PropertyBag+MaxSizeProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextAutoSize/PropertyBag/MaxSizeProperty", feature = "UnityEngine+UIElements+TextAutoSize+PropertyBag+MaxSizeProperty")]
    class TextAutoSize_PropertyBag_MaxSizeProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TextAutoSize, crate::UnityEngine::UIElements::Length> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextAutoSize>) -> crate::UnityEngine::UIElements::Length;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextAutoSize>, value: crate::UnityEngine::UIElements::Length);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextAutoSize+PropertyBag+MinSizeProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextAutoSize/PropertyBag/MinSizeProperty", feature = "UnityEngine+UIElements+TextAutoSize+PropertyBag+MinSizeProperty")]
    class TextAutoSize_PropertyBag_MinSizeProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TextAutoSize, crate::UnityEngine::UIElements::Length> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextAutoSize>) -> crate::UnityEngine::UIElements::Length;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextAutoSize>, value: crate::UnityEngine::UIElements::Length);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextAutoSize+PropertyBag+ModeProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextAutoSize/PropertyBag/ModeProperty", feature = "UnityEngine+UIElements+TextAutoSize+PropertyBag+ModeProperty")]
    class TextAutoSize_PropertyBag_ModeProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::TextAutoSize, crate::UnityEngine::UIElements::TextAutoSizeMode> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextAutoSize>) -> crate::UnityEngine::UIElements::TextAutoSizeMode;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::TextAutoSize>, value: crate::UnityEngine::UIElements::TextAutoSizeMode);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
